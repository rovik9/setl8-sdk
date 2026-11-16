import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";
import { ComputeBudgetInstruction, Message, Transaction } from "@solana/web3.js";
import * as sdk from "../dist/index.js";

const fixtures = JSON.parse(readFileSync(new URL("../../../fixtures/lifecycle.json", import.meta.url)));
const config = sdk.createDevelopmentConfig({ interfaceId: sdk.protocol.interfaceId, cluster: "localnet", genesisHash: new Uint8Array(32).fill(7),
  levProgramId: new sdk.PublicKey(sdk.protocol.levProgramId), vaultProgramId: new sdk.PublicKey(sdk.protocol.vaultProgramId) });
const first = fixtures.cases[0];
const bytes = text => Uint8Array.from(Buffer.from(text, "hex"));
const key = (value, name) => new sdk.PublicKey(value.pdas[name].address);
const normalize = value => Object.fromEntries(Object.entries(value).map(([name, field]) => [name,
  field instanceof sdk.PublicKey ? Buffer.from(field.toBytes()).toString("hex") : field instanceof Uint8Array ? Buffer.from(field).toString("hex") : field.toString()]));

test("every independently packed account and event field decodes exactly, including values above safe Number precision", () => {
  assert.equal(fixtures.cases.length, 70);
  for (const value of fixtures.cases) {
    assert.deepEqual(normalize(sdk.decodeTradingAccount(config, key(value, "tradingAccount"), config.levProgramId, bytes(value.tradingAccount.data))), value.tradingAccount.expected);
    assert.deepEqual(normalize(sdk.decodeWalletProfile(config, key(value, "wallet"), config.levProgramId, bytes(value.walletProfile.data))), value.walletProfile.expected);
    assert.deepEqual(normalize(sdk.decodePassRequestedCpi(config, config.levProgramId, bytes(value.passRequested.data))), value.passRequested.expected);
    assert.deepEqual(normalize(sdk.decodeAccountAbandonedCpi(config, config.levProgramId, bytes(value.accountAbandoned.data))), value.accountAbandoned.expected);
  }
});

test("stored account decoding rejects the wrong owner, address, type, size, identity and bump", () => {
  for (const [name, addressName, bumpOffset, decode] of [["tradingAccount", "tradingAccount", 164, sdk.decodeTradingAccount], ["walletProfile", "wallet", 49, sdk.decodeWalletProfile]]) {
    const data = bytes(first[name].data);
    const address = key(first, addressName);
    assert.throws(() => decode(config, address, config.vaultProgramId, data), { code: "WrongOwner" });
    assert.throws(() => decode(config, config.vaultProgramId, config.levProgramId, data), { code: "InvalidAddress" });
    for (let length = 0; length < data.length; length++) assert.throws(() => decode(config, address, config.levProgramId, data.subarray(0, length)), { code: "InvalidLength" });
    assert.throws(() => decode(config, address, config.levProgramId, new Uint8Array([...data, 0])), { code: "InvalidLength" });
    for (let offset = 0; offset < 8; offset++) {
      const changed = data.slice();
      changed[offset] ^= 1;
      assert.throws(() => decode(config, address, config.levProgramId, changed), { code: "InvalidDiscriminator" });
    }
    const bump = data.slice();
    bump[bumpOffset] ^= 1;
    assert.throws(() => decode(config, address, config.levProgramId, bump), { code: "InvalidBump" });
    const trader = data.slice();
    trader[8] ^= 1;
    assert.throws(() => decode(config, address, config.levProgramId, trader), { code: "InvalidAddress" });
  }
});

test("every malformed flag and unknown state is refused while violation pass state 3 remains readable", () => {
  const data = bytes(first.tradingAccount.data);
  const address = key(first, "tradingAccount");
  for (const offset of [160, 161, 165, 166]) {
    for (let invalid = 2; invalid <= 255; invalid++) {
      const changed = data.slice();
      changed[offset] = invalid;
      assert.throws(() => sdk.decodeTradingAccount(config, address, config.levProgramId, changed), { code: "InvalidFlag" });
    }
  }
  for (const [offset, code] of [[158, "UnknownStatus"], [162, "UnknownPassState"]]) {
    for (let invalid = 4; invalid <= 255; invalid++) {
      const changed = data.slice();
      changed[offset] = invalid;
      assert.throws(() => sdk.decodeTradingAccount(config, address, config.levProgramId, changed), { code });
    }
  }
  const violation = data.slice();
  violation[162] = 3;
  assert.equal(sdk.decodeTradingAccount(config, address, config.levProgramId, violation).passPending, 3);
  for (let invalid = 2; invalid <= 255; invalid++) {
    const changed = bytes(first.walletProfile.data);
    changed[50] = invalid;
    assert.throws(() => sdk.decodeWalletProfile(config, key(first, "wallet"), config.levProgramId, changed), { code: "InvalidFlag" });
  }
});

test("account and event decoders handle byte offsets and never retain mutable Buffer views", () => {
  for (const [name, addressName, decode, copiedField] of [["tradingAccount", "tradingAccount", sdk.decodeTradingAccount, "journalHash"], ["walletProfile", "wallet", sdk.decodeWalletProfile, "pad"]]) {
    const original = Buffer.from(first[name].data, "hex");
    const padded = Buffer.concat([Buffer.alloc(7), original, Buffer.alloc(11)]);
    const input = padded.subarray(7, 7 + original.length);
    const result = decode(config, key(first, addressName), config.levProgramId, input);
    assert.deepEqual(normalize(result), first[name].expected);
    const snapshot = new Uint8Array(result[copiedField]);
    input.fill(0);
    assert.deepEqual(result[copiedField], snapshot);
    assert.equal(Buffer.from(result.trader.toBytes()).toString("hex"), first.trader);
    result[copiedField].fill(255);
    assert(input.every(value => value === 0));
  }
  const padded = Buffer.concat([Buffer.alloc(9), Buffer.from(first.passRequested.data, "hex")]);
  const event = sdk.decodePassRequestedCpi(config, config.levProgramId, padded.subarray(9));
  const hash = new Uint8Array(event.journalHash);
  padded.fill(0);
  assert.deepEqual(event.journalHash, hash);
});

test("new lifecycle events require the correct program, CPI tag, type discriminator and exact length", () => {
  for (const [name, decode] of [["passRequested", sdk.decodePassRequestedCpi], ["accountAbandoned", sdk.decodeAccountAbandonedCpi]]) {
    const data = bytes(first[name].data);
    assert.throws(() => decode(config, config.vaultProgramId, data));
    for (let length = 0; length < data.length; length++) assert.throws(() => decode(config, config.levProgramId, data.subarray(0, length)));
    assert.throws(() => decode(config, config.levProgramId, new Uint8Array([...data, 0])));
    assert.throws(() => decode(config, config.levProgramId, data.subarray(8)));
    for (let offset = 0; offset < 16; offset++) {
      const changed = data.slice();
      changed[offset] ^= 1;
      assert.throws(() => decode(config, config.levProgramId, changed));
    }
  }
});

test("closure has a writable trader and release includes the documented compute budget before the raw instruction", () => {
  const trader = new sdk.PublicKey(bytes(first.trader));
  const challenge = (1n << 64n) - 1n;
  const close = sdk.buildCloseAccount(config, trader, challenge);
  assert.equal(close.keys.length, 2);
  assert.deepEqual(close.keys.map(value => [value.isSigner, value.isWritable]), [[true, true], [false, true]]);
  const plan = sdk.buildReleaseAccountPlan(config, trader, challenge);
  assert.equal(plan.computeUnitLimit, 400000);
  assert.deepEqual(plan.requiredSigners, [trader]);
  assert.equal(plan.instructions.length, 2);
  assert.equal(ComputeBudgetInstruction.decodeSetComputeUnitLimit(plan.instructions[0]).units, 400000);
  assert.deepEqual(plan.instructions[1], sdk.buildReleaseAccount(config, trader, challenge));
  const request = sdk.buildRequestAdvance(config, trader, challenge);
  assert.deepEqual(request.keys, plan.instructions[1].keys);
  assert.notDeepEqual(request.data, plan.instructions[1].data);
});

test("new builders and PDA helpers reject lossy challenges and all lifecycle entry points validate configuration", () => {
  const trader = new sdk.PublicKey(bytes(first.trader));
  for (const build of [sdk.buildRequestAdvance, sdk.buildReleaseAccount, sdk.buildReleaseAccountPlan, sdk.buildCloseAccount, sdk.deriveVaultTraderState]) {
    for (const challenge of [-1n, 1n << 64n, 0, 9007199254740992, "0"]) assert.throws(() => build(config, trader, challenge));
    assert.throws(() => build({ ...config, interfaceId: "v2" }, trader, 0n));
  }
  const invalid = { ...config, interfaceId: "v2" };
  assert.throws(() => sdk.decodeTradingAccount(invalid, key(first, "tradingAccount"), config.levProgramId, bytes(first.tradingAccount.data)));
  assert.throws(() => sdk.decodeWalletProfile(invalid, key(first, "wallet"), config.levProgramId, bytes(first.walletProfile.data)));
  assert.throws(() => sdk.decodePassRequestedCpi(invalid, config.levProgramId, bytes(first.passRequested.data)));
  assert.throws(() => sdk.decodeAccountAbandonedCpi(invalid, config.levProgramId, bytes(first.accountAbandoned.data)));
});

test("release plans assemble into unsigned legacy messages with the caller's explicit payer and blockhash", () => {
  const trader = new sdk.PublicKey(bytes(first.trader));
  const plan = sdk.buildReleaseAccountPlan(config, trader, 0n);
  for (const payer of [trader, new sdk.PublicKey(new Uint8Array(32).fill(17))]) {
    const transaction = new Transaction({ feePayer: payer, recentBlockhash: new sdk.PublicKey(new Uint8Array(32).fill(7)).toBase58() }).add(...plan.instructions);
    const messageBytes = transaction.serializeMessage();
    const message = Message.from(messageBytes);
    const signatures = payer.equals(trader) ? 1 : 2;
    assert.equal(message.header.numRequiredSignatures, signatures);
    assert(message.accountKeys[0].equals(payer));
    assert(message.accountKeys.slice(0, signatures).some(value => value.equals(trader)));
    assert.equal(message.instructions.length, 2);
    assert(message.accountKeys[message.instructions[0].programIdIndex].equals(plan.instructions[0].programId));
    assert(message.accountKeys[message.instructions[1].programIdIndex].equals(config.levProgramId));
    assert(1 + signatures * 64 + messageBytes.length <= 1232);
    assert.equal(transaction.signatures.every(value => value.signature === null), true);
  }
});
