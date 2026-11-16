import assert from "node:assert/strict";
import test from "node:test";
import { readFileSync } from "node:fs";
import * as sdk from "../dist/index.js";
import { config, bytes, identity, decodeRecord, evaluate, inputAccounts, normalize } from "./extended-support.mjs";

const fixtures = JSON.parse(readFileSync(new URL("../../../fixtures/extended.json", import.meta.url))).cases;

test("all extended source-packed records preserve every field", () => {
  for (const fixture of fixtures) {
    const actual = evaluate(fixture);
    for (const [name, record] of Object.entries(fixture.records)) assert.deepEqual(actual.records[name], record.expected, name);
  }
});

test("all extended records reject every truncation, trailing bytes and wrong identity", () => {
  const fixture = fixtures[0];
  for (const [name, record] of Object.entries(fixture.records)) {
    const { owner, address } = identity(fixture, name);
    const data = bytes(record.data);
    for (let length = 0; length < data.length; length++) assert.throws(() => decodeRecord(fixture, name, owner, address, data.subarray(0, length)), sdk.DecodeError, `${name} ${length}`);
    assert.throws(() => decodeRecord(fixture, name, owner, address, Buffer.concat([data, Buffer.of(0)])), sdk.DecodeError);
    assert.throws(() => decodeRecord(fixture, name, new sdk.PublicKey(new Uint8Array(32)), address, data), sdk.DecodeError);
    const altered = Buffer.from(data);
    altered[0] ^= 1;
    assert.throws(() => decodeRecord(fixture, name, owner, address, altered), sdk.DecodeError);
    if (["SectorConfig", "RuleSet", "Market", "VaultState"].includes(name)) {
      assert.throws(() => decodeRecord(fixture, name, owner, new sdk.PublicKey(new Uint8Array(32)), data), sdk.DecodeError);
    } else {
      altered.set(data); altered.fill(255, 8, 16);
      assert.throws(() => decodeRecord(fixture, name, owner, address, altered), sdk.DecodeError);
    }
  }
});

test("malformed counts, bumps, flags and malicious vector lengths fail", () => {
  const fixture = fixtures[0];
  for (const [name, offset, value] of [["SectorConfig", 172, 2], ["SectorConfig", 173, 0], ["RuleSet", 12, 0], ["RuleSet", 12, 11], ["RuleSet", 13, 0], ["RuleSet", 13, 6], ["RuleSet", 520, 0], ["Market", 10, 8], ["Market", 11, 3], ["Market", 70, 7], ["Market", 97, 0], ["VaultState", 256, 2], ["VaultState", 289, 0], ["PausedChanged", 16, 2]]) {
    const { owner, address } = identity(fixture, name);
    const data = bytes(fixture.records[name].data);
    data[offset] = value;
    assert.throws(() => decodeRecord(fixture, name, owner, address, data), sdk.DecodeError, `${name}@${offset}`);
  }
  const data = bytes(fixture.records.EventLog.data);
  data.fill(255, 56, 60);
  assert.throws(() => sdk.decodeLevEventCpi(config, config.levProgramId, data), sdk.DecodeError);
});

test("decoded arrays own storage including nonzero-offset Buffer inputs", () => {
  const fixture = fixtures[1];
  for (const [name, record] of Object.entries(fixture.records)) {
    const { owner, address } = identity(fixture, name);
    const original = bytes(record.data);
    const storage = Buffer.concat([Buffer.alloc(7), original, Buffer.alloc(9)]);
    const decoded = decodeRecord(fixture, name, owner, address, storage.subarray(7, 7 + original.length));
    storage.fill(0);
    assert.deepEqual(normalize(decoded), record.expected);
  }
});

test("156 custom errors are program-scoped, unknown errors remain unknown", () => {
  for (const [name, program] of [["lev", config.levProgramId], ["vault", config.vaultProgramId]]) {
    const idl = JSON.parse(readFileSync(new URL(`../../../fixtures/upstream/${name}/idl.json`, import.meta.url)));
    for (const error of idl.errors) assert.deepEqual(sdk.decodeProgramError(config, program, error.code), { code: error.code, name: error.name, message: error.msg });
    for (const code of [-1, 0, 5999, 6500, 2 ** 32, 6000.1, NaN, Infinity, "6000", 6000n]) assert.equal(sdk.decodeProgramError(config, program, code), null);
  }
  assert.equal(sdk.decodeProgramError(config, new sdk.PublicKey(new Uint8Array(32)), 6000), null);
});

test("purchase inputs reject numeric narrowing and require vault build identity", () => {
  const input = inputAccounts(fixtures[0].input);
  for (const value of [-1, 256, 1.1, NaN, Infinity, "1", 1n]) assert.throws(() => sdk.buildOpenAccount(config, input, value));
  for (const value of [-1n, 1n << 64n, 1, "1"]) {
    assert.throws(() => sdk.buildResetAccount(config, input, value));
    assert.throws(() => sdk.buildOpenAccount(config, { ...input, nextChallengeId: value }, 0));
  }
  for (const value of [-1, 65536, 1.1, "1", 1n]) assert.throws(() => sdk.buildOpenAccount(config, { ...input, rulesetVersion: value }, 0));
  for (const value of [undefined, "mainnet", "toString"]) assert.throws(() => sdk.deriveVaultState(config, value));
  assert.notDeepEqual(sdk.deriveVaultState(config, "default"), sdk.deriveVaultState(config, "localnet"));
  for (const fixture of fixtures) {
    const account = inputAccounts(fixture.input);
    for (const instruction of [sdk.buildOpenAccount(config, account, fixture.input.tierIndex), sdk.buildResetAccount(config, account, BigInt(fixture.input.previousChallengeId))]) {
      assert(instruction.keys[0].pubkey.equals(instruction.keys[1].pubkey));
      assert(instruction.keys[0].isSigner && instruction.keys[0].isWritable);
    }
  }
});
