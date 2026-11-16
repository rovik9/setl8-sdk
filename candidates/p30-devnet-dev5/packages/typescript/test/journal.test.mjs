import assert from "node:assert/strict";
import test from "node:test";
import { readFileSync } from "node:fs";
import * as sdk from "../dist/index.js";
import { config } from "./extended-support.mjs";

const document = JSON.parse(readFileSync(new URL("../../../fixtures/journal.json", import.meta.url)));
const original = JSON.parse(readFileSync(new URL("../../../crates/setl8-sdk/vendor/journal-types/tests/vectors.json", import.meta.url)));
const bytes = value => Buffer.from(value, "hex");
const hex = value => Buffer.from(value).toString("hex");

test("journal original and synthetic corpus rejects malformed bytes and preserves accepted encodings", () => {
  for (const fixture of document.cases) {
    const [decode, encode] = fixture.kind === "event" ? [sdk.decodeJournalEvent, sdk.encodeJournalEvent] : fixture.kind === "proof" ? [sdk.decodePriceProof, sdk.encodePriceProof] : [sdk.decodeJournalBatch, sdk.encodeJournalBatch];
    if (fixture.valid) assert.equal(hex(encode(decode(bytes(fixture.bytes)))), fixture.bytes);
    else assert.throws(() => decode(bytes(fixture.bytes)));
  }
});

test("journal hashing matches original genesis, proof and chain vectors losslessly", async () => {
  for (const fixture of original.feed_ids) assert.equal(hex(await sdk.journalFeedId(fixture.source, fixture.symbol)), fixture.feed_id);
  for (const source of [-1, 256, 1.5, 1n, "1"]) await assert.rejects(() => sdk.journalFeedId(source, "BTC"));
  assert.equal(hex(await sdk.journalGenesisHash(bytes(document.genesis.pubkey))), document.genesis.hash);
  for (const fixture of document.cases.filter(value => value.hash)) {
    const hash = fixture.kind === "proof" ? await sdk.journalProofDigest(sdk.decodePriceProof(bytes(fixture.bytes))) : await sdk.journalNextHash(bytes(fixture.previous), BigInt(fixture.seq), sdk.decodeJournalEvent(bytes(fixture.bytes)), fixture.proof ? sdk.decodePriceProof(bytes(fixture.proof)) : undefined);
    assert.equal(hex(hash), fixture.hash);
  }
  const batch = sdk.decodeJournalBatch(bytes(original.batch3.bytes));
  let previous = batch.prevHash;
  for (const [index, event] of batch.events.entries()) {
    const proof = "proof" in event && event.proof !== 255 ? batch.proofs[event.proof] : undefined;
    previous = await sdk.journalNextHash(previous, batch.firstSeq + BigInt(index), event, proof);
    assert.equal(hex(previous), original.batch3.hashes[index]);
  }
  await assert.rejects(() => sdk.journalNextHash(batch.prevHash, 1n, batch.events[0]));
  await assert.rejects(() => sdk.journalNextHash(batch.prevHash, 1n, batch.events[2], batch.proofs[0]));
});

test("journal strict enums, booleans and all integer boundaries are enforced on encoding", () => {
  const fill = sdk.decodeJournalEvent(bytes(original.events.Fill.bytes));
  for (const value of [-1n, 1n << 64n, 1, "1"]) assert.throws(() => sdk.encodeJournalEvent({ ...fill, qty: value }));
  for (const value of [-(1n << 63n) - 1n, 1n << 63n, 1]) assert.throws(() => sdk.encodeJournalEvent({ ...fill, time: value }));
  for (const value of [2, -1, "0", 0.1, NaN]) assert.throws(() => sdk.encodeJournalEvent({ ...fill, side: value }));
  assert.throws(() => sdk.encodeJournalEvent({ ...fill, orderKind: 3 }));
  assert.throws(() => sdk.encodeJournalEvent({ ...fill, type: "Unknown" }));
  const meta = sdk.decodeJournalEvent(bytes(original.events.Meta.bytes));
  assert.throws(() => sdk.encodeJournalEvent({ ...meta, flat: 1 }));
  assert.throws(() => sdk.encodeJournalEvent({ ...meta, samplesHash: new Uint8Array(31) }));
  const proof = sdk.decodePriceProof(bytes(original.proofs.src255.bytes));
  for (const quantizedValue of [-(1n << 127n) - 1n, 1n << 127n, 1, "1"]) assert.throws(() => sdk.encodePriceProof({ ...proof, quantizedValue }));
  for (const quantizedValue of [-(1n << 127n), (1n << 127n) - 1n]) assert.equal(sdk.decodePriceProof(sdk.encodePriceProof({ ...proof, quantizedValue })).quantizedValue, quantizedValue);
  assert.throws(() => sdk.encodePriceProof({ ...proof, signedUpdate: new Uint8Array(513) }));
});

test("journal batches enforce event/proof counts and indices without deciding business validity", () => {
  const batch = sdk.decodeJournalBatch(bytes(original.batch3.bytes));
  for (const events of [[], Array(9).fill(batch.events[2])]) assert.throws(() => sdk.encodeJournalBatch({ ...batch, events }));
  assert.throws(() => sdk.encodeJournalBatch({ ...batch, proofs: Array(4).fill(batch.proofs[0]) }));
  assert.throws(() => sdk.encodeJournalBatch({ ...batch, events: [{ ...batch.events[0], proof: 2 }] }));
  const encoded = sdk.encodeJournalBatch({ ...batch, events: Array(8).fill(batch.events[2]), proofs: Array(3).fill(batch.proofs[0]) });
  assert.equal(sdk.decodeJournalBatch(encoded).events.length, 8);
  const bad = Buffer.from(encoded); bad.writeUInt32LE(0xffffffff, 40); assert.throws(() => sdk.decodeJournalBatch(bad));
  const proof = bytes(original.proofs.src2.bytes); proof.writeUInt32LE(513, 57); assert.throws(() => sdk.decodePriceProof(proof));
  for (const [name, offset, invalid] of [["Fill", 3, 2], ["Fill", 4, 3], ["Close", 52, 2], ["Close", 61, 6], ["Fee", 1, 2], ["Fail", 9, 2], ["Meta", 9, 2]]) {
    const data = bytes(original.events[name].bytes); data[offset] = invalid; assert.throws(() => sdk.decodeJournalEvent(data), name);
  }
});

test("evaluator plans preserve supplied budget/format and reject malformed transport metadata", () => {
  const accounts = { evaluator: new sdk.PublicKey(new Uint8Array(32).fill(8)), trader: new sdk.PublicKey(new Uint8Array(32).fill(9)), challengeId: 0n, rulesetVersion: 1 };
  const input = { kind: "PostJournal", batchBytes: bytes(original.batch3.bytes), markets: [3], cuLimit: 271000n, txFormat: "Legacy" };
  const plan = sdk.buildEvaluatorBatchPlan(config, accounts, input);
  assert.equal(plan.computeUnitLimit, 271000);
  assert.equal(plan.txFormat, "Legacy");
  assert.equal(plan.instructions[1].data.readUInt32LE(8), input.batchBytes.length);
  assert.deepEqual(plan.instructions[1].data.subarray(12), input.batchBytes);
  const compiled = sdk.compileEvaluatorBatch(config, accounts, input, { recentBlockhash: accounts.trader.toBase58() });
  assert.equal(compiled.computeUnitLimit, 271000);
  assert(compiled.requiredSigners[0].equals(accounts.evaluator));
  for (const change of [{ cuLimit: 0n }, { cuLimit: 1400001n }, { cuLimit: 270000 }, { markets: [] }, { markets: [3, 3] }, { markets: [3, 2] }, { markets: [-1, 3] }, { txFormat: "auto" }, { kind: "Other" }, { kind: "ReportFail", reason: 2 }, { batchBytes: new Uint8Array(0) }]) assert.throws(() => sdk.buildEvaluatorBatchPlan(config, accounts, { ...input, ...change }));
  assert.throws(() => sdk.compileEvaluatorBatch(config, accounts, { ...input, txFormat: "V0Lookup" }, { recentBlockhash: accounts.trader.toBase58() }), /lookup/);
});
