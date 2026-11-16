import { PublicKey, type AccountMeta } from "@solana/web3.js";
import { Reader, DecodeError } from "./wire.js";
import { Writer } from "./journal-wire.js";

export interface BindingOptions { adminApproval?: "both" | "adminA" | "adminB"; remainingAccounts?: readonly AccountMeta[]; }

export function validateOptions(program: string, method: string, options: BindingOptions): void {
  if (options.adminApproval !== undefined && !["both", "adminA", "adminB"].includes(options.adminApproval)) throw new Error("Invalid admin approval");
  const remaining = options.remainingAccounts ?? [];
  if (program === "lev" && ["post_journal", "report_fail"].includes(method)) {
    if (remaining.length > 8 || remaining.some(meta => meta.isSigner || meta.isWritable)) throw new Error("Journal remaining accounts must be at most eight read-only nonsigners");
  } else if (program === "vault" && method === "settle_claims") {
    if (remaining.length < 3 || remaining.length > 18 || remaining.length % 3 !== 0 || remaining.some(meta => meta.isSigner || !meta.isWritable)) throw new Error("Settlement needs one to six writable nonsigner triples");
  } else if (remaining.length) throw new Error("Instruction does not support remaining accounts");
}

export function accountMeta(pubkey: PublicKey, isSigner: boolean, isWritable: boolean): AccountMeta {
  if (!(pubkey instanceof PublicKey)) throw new TypeError("Expected a PublicKey account");
  return { pubkey, isSigner, isWritable };
}
export function readVector<Value>(reader: Reader, read: () => Value): Value[] {
  const count = reader.u32(); if (count > 32) throw new DecodeError("InvalidLength");
  return Array.from({ length: count }, read);
}
export function readBoundedBytes(reader: Reader): Uint8Array {
  const count = reader.u32(); if (count > 8192) throw new DecodeError("InvalidLength"); return reader.take(count);
}
export function writeCount(writer: Writer, count: number): void {
  if (!Number.isSafeInteger(count) || count < 0 || count > 32) throw new RangeError("Vector exceeds 32 entries");
  writer.u32(count);
}
export function writeBytes(writer: Writer, value: Uint8Array): void {
  if (!(value instanceof Uint8Array) || value.length > 8192) throw new RangeError("Byte vector exceeds 8192 bytes");
  writer.u32(value.length); writer.fixed(value, value.length);
}
export function writePublicKey(writer: Writer, value: PublicKey): void {
  if (!(value instanceof PublicKey)) throw new TypeError("Expected PublicKey");
  writer.fixed(value.toBytes(), 32);
}
