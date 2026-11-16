import { AddressLookupTableAccount, AddressLookupTableProgram, ComputeBudgetProgram, PublicKey, TransactionMessage, VersionedTransaction, type TransactionInstruction, type VersionedMessage } from "@solana/web3.js";
import { type DevelopmentConfig, validateDevelopmentConfig } from "./config.js";

export interface LookupTableInput {
  address: PublicKey;
  owner: PublicKey;
  data: Uint8Array;
  observedSlot: number;
}

export interface UnsignedTransactionInput {
  feePayer: PublicKey;
  recentBlockhash: string;
  instructions: readonly TransactionInstruction[];
  computeUnitLimit: number;
  priorityFeeMicroLamports?: bigint;
  format: "legacy" | "v0";
  lookupTables?: readonly LookupTableInput[];
}

export interface UnsignedTransactionResult {
  message: VersionedMessage;
  serializedMessage: Uint8Array;
  unsignedTransaction: Uint8Array;
  requiredSigners: PublicKey[];
  transactionSize: number;
  computeUnitLimit: number;
  format: "legacy" | "v0";
}

export function decodeLookupTable(input: LookupTableInput): AddressLookupTableAccount {
  if (!input.owner.equals(AddressLookupTableProgram.programId)) throw new Error("Wrong lookup table owner");
  if (!(input.data instanceof Uint8Array) || input.data.length < 56 || input.data.length > 56 + 256 * 32 || (input.data.length - 56) % 32 !== 0) throw new Error("Invalid lookup table length");
  if (!Number.isSafeInteger(input.observedSlot) || input.observedSlot < 0) throw new Error("Invalid lookup observation slot");
  if (input.data[21] !== 0 && input.data[21] !== 1) throw new Error("Invalid lookup authority option");
  const state = AddressLookupTableAccount.deserialize(input.data);
  const table = new AddressLookupTableAccount({ key: new PublicKey(input.address.toBytes()), state });
  if (!table.isActive()) throw new Error("Deactivated lookup tables are unsupported");
  if (!Number.isSafeInteger(state.lastExtendedSlot) || state.lastExtendedSlot < 0 || state.lastExtendedSlot >= input.observedSlot) throw new Error("Lookup table must be observed after its extension slot");
  if (state.lastExtendedSlotStartIndex > state.addresses.length) throw new Error("Invalid lookup extension index");
  return table;
}

export function compileUnsignedTransaction(config: DevelopmentConfig, input: UnsignedTransactionInput): UnsignedTransactionResult {
  validateDevelopmentConfig(config);
  if (input.format !== "legacy" && input.format !== "v0") throw new Error("Explicit legacy or v0 format required");
  if (!Number.isSafeInteger(input.computeUnitLimit) || input.computeUnitLimit < 1 || input.computeUnitLimit > 1_400_000) throw new RangeError("Compute limit must be 1..1400000");
  if (input.priorityFeeMicroLamports !== undefined && (typeof input.priorityFeeMicroLamports !== "bigint" || input.priorityFeeMicroLamports < 0n || input.priorityFeeMicroLamports > (1n << 64n) - 1n)) throw new RangeError("Priority fee must be a u64 bigint");
  if (typeof input.recentBlockhash !== "string" || new PublicKey(input.recentBlockhash).toBase58() !== input.recentBlockhash) throw new Error("Expected canonical 32-byte blockhash");
  if (input.instructions.length === 0) throw new Error("At least one application instruction required");
  if (input.instructions.some(instruction => instruction.programId.equals(ComputeBudgetProgram.programId))) throw new Error("Pass application instructions only; compiler owns compute-budget instructions");
  const tableInputs = input.lookupTables ?? [];
  if (input.format === "legacy" && tableInputs.length !== 0) throw new Error("Legacy transactions cannot use lookup tables");
  if (input.format === "v0" && tableInputs.length === 0) throw new Error("v0 requires explicit lookup table snapshots");
  if (new Set(tableInputs.map(table => table.address.toBase58())).size !== tableInputs.length) throw new Error("Duplicate lookup table address");
  const tables = tableInputs.map(decodeLookupTable);
  const instructions = [ComputeBudgetProgram.setComputeUnitLimit({ units: input.computeUnitLimit })];
  if (input.priorityFeeMicroLamports !== undefined) instructions.push(ComputeBudgetProgram.setComputeUnitPrice({ microLamports: input.priorityFeeMicroLamports }));
  instructions.push(...input.instructions);
  const transactionMessage = new TransactionMessage({ payerKey: input.feePayer, recentBlockhash: input.recentBlockhash, instructions });
  const message = input.format === "legacy" ? transactionMessage.compileToLegacyMessage() : transactionMessage.compileToV0Message(tables);
  if (message.version === 0 && message.addressTableLookups.length === 0) throw new Error("No provided lookup table contributes any account");
  let serializedMessage: Uint8Array;
  let unsignedTransaction: Uint8Array;
  try {
    serializedMessage = new Uint8Array(message.serialize());
    unsignedTransaction = new VersionedTransaction(message).serialize();
  } catch {
    throw new Error("Transaction exceeds supported serialization bounds");
  }
  if (unsignedTransaction.length > 1232) throw new Error(`Transaction is ${unsignedTransaction.length} bytes; maximum is 1232 including signatures and budget instructions`);
  return { message, serializedMessage, unsignedTransaction, requiredSigners: message.staticAccountKeys.slice(0, message.header.numRequiredSignatures), transactionSize: unsignedTransaction.length, computeUnitLimit: input.computeUnitLimit, format: input.format };
}
