import assert from "node:assert/strict";
import test from "node:test";
import { readFileSync } from "node:fs";
import { AddressLookupTableProgram, ComputeBudgetInstruction, ComputeBudgetProgram, PublicKey, TransactionInstruction, TransactionMessage, VersionedTransaction } from "@solana/web3.js";
import * as sdk from "../dist/index.js";
import { config, inputAccounts } from "./extended-support.mjs";

const fixture = JSON.parse(readFileSync(new URL("../../../fixtures/extended.json", import.meta.url))).cases[0];
const accounts = inputAccounts(fixture.input);
const key = number => new PublicKey(new Uint8Array(32).fill(number));
const base = { feePayer: accounts.trader, recentBlockhash: key(71).toBase58(), instructions: [sdk.buildOpenAccount(config, accounts, 0)], computeUnitLimit: 400000, format: "legacy" };

function table(addresses, overrides = {}) {
  const data = Buffer.alloc(56 + addresses.length * 32);
  data.writeUInt32LE(1);
  data.writeBigUInt64LE((1n << 64n) - 1n, 4);
  data.writeBigUInt64LE(50n, 12);
  data[20] = 0;
  data[21] = 0;
  addresses.forEach((address, index) => data.set(address.toBytes(), 56 + 32 * index));
  return { address: key(70), owner: AddressLookupTableProgram.programId, observedSlot: 51, data, ...overrides };
}

test("unsigned legacy purchase/reset messages preserve accounts, payer and exact budgets", () => {
  for (const instruction of [base.instructions[0], sdk.buildResetAccount(config, accounts, 7n)]) {
    for (const payer of [accounts.trader, key(72)]) {
      const output = sdk.compileUnsignedTransaction(config, { ...base, instructions: [instruction], feePayer: payer, priorityFeeMicroLamports: (1n << 64n) - 1n });
      const decoded = VersionedTransaction.deserialize(output.unsignedTransaction);
      assert.equal(output.format, "legacy");
      assert(output.transactionSize <= 1232);
      assert.equal(output.transactionSize, output.unsignedTransaction.length);
      assert.equal(output.requiredSigners.length, payer.equals(accounts.trader) ? 1 : 2);
      assert(output.requiredSigners[0].equals(payer));
      assert(decoded.signatures.every(signature => signature.every(byte => byte === 0)));
      assert.deepEqual(new Uint8Array(decoded.message.serialize()), output.serializedMessage);
      const instructions = TransactionMessage.decompile(decoded.message).instructions;
      assert.equal(ComputeBudgetInstruction.decodeSetComputeUnitLimit(instructions[0]).units, 400000);
      assert.equal(ComputeBudgetInstruction.decodeSetComputeUnitPrice(instructions[1]).microLamports, (1n << 64n) - 1n);
      assert.deepEqual(instructions[2].data, instruction.data);
      assert.deepEqual(instructions[2].keys.map(meta => meta.pubkey.toBase58()), instruction.keys.map(meta => meta.pubkey.toBase58()));
    }
  }
});

test("v0 uses actual lookup contents while signer and program remain static", () => {
  const addresses = [...new Map(base.instructions[0].keys.map(meta => [meta.pubkey.toBase58(), meta.pubkey])).values(), config.levProgramId, ComputeBudgetProgram.programId];
  const snapshot = table(addresses);
  const output = sdk.compileUnsignedTransaction(config, { ...base, format: "v0", lookupTables: [snapshot] });
  assert.equal(output.message.version, 0);
  assert.equal(output.message.addressTableLookups.length, 1);
  assert(output.message.staticAccountKeys.some(address => address.equals(accounts.trader)));
  assert(output.message.staticAccountKeys.some(address => address.equals(config.levProgramId)));
  assert(output.message.staticAccountKeys.some(address => address.equals(ComputeBudgetProgram.programId)));
  const restored = TransactionMessage.decompile(output.message, { addressLookupTableAccounts: [sdk.decodeLookupTable(snapshot)] });
  assert.deepEqual(restored.instructions[1].keys.map(meta => meta.pubkey.toBase58()), base.instructions[0].keys.map(meta => meta.pubkey.toBase58()));
  assert(output.transactionSize < sdk.compileUnsignedTransaction(config, base).transactionSize);
});

test("packet boundary includes signatures and optional priority-fee bytes", () => {
  const instruction = length => new TransactionInstruction({ programId: key(73), keys: [], data: Buffer.alloc(length) });
  let largest;
  for (let length = 900; length < 1100; length++) {
    try { largest = { length, output: sdk.compileUnsignedTransaction(config, { ...base, instructions: [instruction(length)] }) }; }
    catch { break; }
  }
  assert.equal(largest.output.transactionSize, 1232);
  assert.throws(() => sdk.compileUnsignedTransaction(config, { ...base, instructions: [instruction(largest.length + 1)] }), /1232|bounds/);
  assert.throws(() => sdk.compileUnsignedTransaction(config, { ...base, instructions: [instruction(largest.length)], priorityFeeMicroLamports: 0n }), /1232|bounds/);
  assert.throws(() => sdk.compileUnsignedTransaction(config, { ...base, instructions: [instruction(100000)] }), /bounds/);
});

test("legacy oversize does not silently change format; v0 can fit the same accounts", () => {
  const keys = Array.from({ length: 35 }, (_, index) => ({ pubkey: key(index + 80), isSigner: false, isWritable: index % 2 === 0 }));
  const instruction = new TransactionInstruction({ programId: key(75), keys, data: Buffer.of(1) });
  assert.throws(() => sdk.compileUnsignedTransaction(config, { ...base, instructions: [instruction] }), /1232|bounds/);
  const output = sdk.compileUnsignedTransaction(config, { ...base, instructions: [instruction], format: "v0", lookupTables: [table(keys.map(meta => meta.pubkey))] });
  assert(output.transactionSize <= 1232);
});

test("invalid compute, format, blockhash, duplicate budgets and table configuration fail closed", () => {
  for (const computeUnitLimit of [0, -1, 1.5, 1400001, NaN, "400000", 400000n]) assert.throws(() => sdk.compileUnsignedTransaction(config, { ...base, computeUnitLimit }));
  for (const priorityFeeMicroLamports of [-1n, 1n << 64n, 1, "1"]) assert.throws(() => sdk.compileUnsignedTransaction(config, { ...base, priorityFeeMicroLamports }));
  for (const format of [undefined, "automatic", 0]) assert.throws(() => sdk.compileUnsignedTransaction(config, { ...base, format }));
  for (const recentBlockhash of ["", "invalid", "1", 42]) assert.throws(() => sdk.compileUnsignedTransaction(config, { ...base, recentBlockhash }));
  assert.throws(() => sdk.compileUnsignedTransaction(config, { ...base, instructions: [] }));
  assert.throws(() => sdk.compileUnsignedTransaction(config, { ...base, instructions: sdk.buildReleaseAccountPlan(config, accounts.trader, 0n).instructions }), /compiler owns/);
  assert.throws(() => sdk.compileUnsignedTransaction(config, { ...base, format: "v0" }));
  const snapshot = table([key(74)]);
  assert.throws(() => sdk.compileUnsignedTransaction(config, { ...base, lookupTables: [snapshot] }));
  assert.throws(() => sdk.compileUnsignedTransaction(config, { ...base, format: "v0", lookupTables: [snapshot] }), /contributes/);
  assert.throws(() => sdk.compileUnsignedTransaction(config, { ...base, format: "v0", lookupTables: [snapshot, snapshot] }), /Duplicate/);
});

test("lookup snapshots reject wrong owners, shape, inactive or not-yet-active tables", () => {
  const snapshot = table([key(74)]);
  for (let length = 0; length < snapshot.data.length; length++) {
    if (length !== 56) assert.throws(() => sdk.decodeLookupTable({ ...snapshot, data: snapshot.data.subarray(0, length) }));
  }
  assert.throws(() => sdk.decodeLookupTable({ ...snapshot, owner: config.levProgramId }));
  for (const observedSlot of [-1, 50, 49, NaN, 51.1, Number.MAX_SAFE_INTEGER + 1]) assert.throws(() => sdk.decodeLookupTable({ ...snapshot, observedSlot }));
  for (const [offset, value] of [[0, 2], [4, 0], [20, 2], [21, 2]]) {
    const data = Buffer.from(snapshot.data); data[offset] = value;
    assert.throws(() => sdk.decodeLookupTable({ ...snapshot, data }));
  }
  const data = Buffer.from(snapshot.data); data.writeBigUInt64LE(1n << 63n, 12);
  assert.throws(() => sdk.decodeLookupTable({ ...snapshot, data, observedSlot: Number.MAX_SAFE_INTEGER }));
});

test("evaluator v0 compiler preserves supplied format/budget and source account order", () => {
  const vectors = JSON.parse(readFileSync(new URL("../../../crates/setl8-sdk/vendor/journal-types/tests/vectors.json", import.meta.url)));
  const journalAccounts = { evaluator: accounts.mint, trader: accounts.trader, challengeId: accounts.nextChallengeId, rulesetVersion: accounts.rulesetVersion };
  for (const kind of [{ kind: "PostJournal" }, { kind: "ReportFail", reason: 1 }]) {
    const input = { ...kind, batchBytes: Buffer.from(vectors.batch3.bytes, "hex"), markets: [3], cuLimit: 271000n, txFormat: "V0Lookup" };
    const plan = sdk.buildEvaluatorBatchPlan(config, journalAccounts, input);
    const application = plan.instructions[1];
    const snapshot = table(application.keys.filter(meta => !meta.isSigner).map(meta => meta.pubkey));
    const compiled = sdk.compileEvaluatorBatch(config, journalAccounts, input, { recentBlockhash: base.recentBlockhash, priorityFeeMicroLamports: 17n, lookupTables: [snapshot] });
    assert.equal(compiled.format, "v0");
    assert.equal(compiled.computeUnitLimit, 271000);
    assert.equal(compiled.requiredSigners.length, 1);
    assert(compiled.requiredSigners[0].equals(journalAccounts.evaluator));
    const decoded = TransactionMessage.decompile(compiled.message, { addressLookupTableAccounts: [sdk.decodeLookupTable(snapshot)] });
    assert.equal(ComputeBudgetInstruction.decodeSetComputeUnitLimit(decoded.instructions[0]).units, 271000);
    assert.deepEqual(decoded.instructions[2].data, application.data);
    assert.deepEqual(decoded.instructions[2].keys, application.keys);
  }
});
