import { Reader, DecodeError } from "./wire.js";
import { Writer } from "./journal-wire.js";
import { readJournalEvent, writeJournalEvent, type JournalEvent } from "./journal-generated.js";

export interface PriceProof {
  source: number;
  feedId: Uint8Array;
  timestampNs: bigint;
  quantizedValue: bigint;
  signedUpdate: Uint8Array;
}

export interface JournalBatch {
  firstSeq: bigint;
  prevHash: Uint8Array;
  events: JournalEvent[];
  proofs: PriceProof[];
}

export function encodeJournalEvent(value: JournalEvent): Uint8Array {
  const writer = new Writer(); writeJournalEvent(writer, value); return writer.finish();
}

export function decodeJournalEvent(data: Uint8Array): JournalEvent {
  const reader = new Reader(data); const value = readJournalEvent(reader); reader.finish(); return value;
}

function writeProof(writer: Writer, value: PriceProof): void {
  if (!(value.signedUpdate instanceof Uint8Array) || value.signedUpdate.length > 512) throw new RangeError("Signed update exceeds 512 bytes");
  writer.u8(value.source); writer.fixed(value.feedId, 32); writer.u64(value.timestampNs); writer.i128(value.quantizedValue);
  writer.u32(value.signedUpdate.length); writer.fixed(value.signedUpdate, value.signedUpdate.length);
}

function readProof(reader: Reader): PriceProof {
  const source = reader.u8(); const feedId = reader.take(32); const timestampNs = reader.u64();
  const low = reader.u64(); const high = reader.u64();
  const quantizedValue = BigInt.asIntN(128, low | (high << 64n));
  const length = reader.u32();
  if (length > 512) throw new DecodeError("InvalidLength");
  return { source, feedId, timestampNs, quantizedValue, signedUpdate: reader.take(length) };
}

export function encodePriceProof(value: PriceProof): Uint8Array {
  const writer = new Writer(); writeProof(writer, value); return writer.finish();
}

export function decodePriceProof(data: Uint8Array): PriceProof {
  const reader = new Reader(data); const value = readProof(reader); reader.finish(); return value;
}

function validateBatch(value: JournalBatch): void {
  if (value.events.length < 1 || value.events.length > 8 || value.proofs.length > 3) throw new DecodeError("InvalidValue");
  for (const event of value.events) {
    if ("proof" in event && event.proof !== 255 && (!Number.isSafeInteger(event.proof) || event.proof < 0 || event.proof >= value.proofs.length)) throw new DecodeError("InvalidValue");
  }
}

export function encodeJournalBatch(value: JournalBatch): Uint8Array {
  validateBatch(value);
  const writer = new Writer(); writer.u64(value.firstSeq); writer.fixed(value.prevHash, 32); writer.u32(value.events.length);
  value.events.forEach(event => writeJournalEvent(writer, event)); writer.u32(value.proofs.length);
  value.proofs.forEach(proof => writeProof(writer, proof)); return writer.finish();
}

export function decodeJournalBatch(data: Uint8Array): JournalBatch {
  const reader = new Reader(data); const firstSeq = reader.u64(); const prevHash = reader.take(32); const eventCount = reader.u32();
  if (eventCount < 1 || eventCount > 8) throw new DecodeError("InvalidValue");
  const events = Array.from({ length: eventCount }, () => readJournalEvent(reader)); const proofCount = reader.u32();
  if (proofCount > 3) throw new DecodeError("InvalidValue");
  const proofs = Array.from({ length: proofCount }, () => readProof(reader)); reader.finish();
  const batch = { firstSeq, prevHash, events, proofs }; validateBatch(batch); return batch;
}

async function hash(parts: Uint8Array[]): Promise<Uint8Array> {
  const writer = new Writer(); parts.forEach(part => writer.fixed(part, part.length));
  return new Uint8Array(await globalThis.crypto.subtle.digest("SHA-256", writer.finish()));
}

export async function journalGenesisHash(account: Uint8Array): Promise<Uint8Array> {
  const writer = new Writer(); writer.fixed(account, 32);
  return hash([Uint8Array.from([83, 76, 56, 76, 69, 86]), writer.finish()]);
}

export async function journalProofDigest(proof: PriceProof): Promise<Uint8Array> {
  return hash([encodePriceProof(proof)]);
}

export async function journalFeedId(source: number, symbol: string): Promise<Uint8Array> {
  if (typeof symbol !== "string") throw new TypeError("Expected a UTF-8 symbol string");
  const writer = new Writer(); writer.u8(source);
  return hash([Uint8Array.from([83, 76, 56, 70, 69, 69, 68]), writer.finish(), new Uint8Array(new TextEncoder().encode(symbol))]);
}

export async function journalNextHash(previous: Uint8Array, sequence: bigint, event: JournalEvent, proof?: PriceProof): Promise<Uint8Array> {
  const references = "proof" in event && event.proof !== 255;
  if (references !== (proof !== undefined)) throw new Error("Event/proof presence mismatch");
  const writer = new Writer(); writer.fixed(previous, 32); writer.u64(sequence);
  const encodedEvent = encodeJournalEvent(event);
  const digest = proof === undefined ? new Uint8Array(32) : await journalProofDigest(proof);
  return hash([Uint8Array.from([83, 76, 56, 76, 69, 86, 49]), writer.finish(), encodedEvent, digest]);
}
