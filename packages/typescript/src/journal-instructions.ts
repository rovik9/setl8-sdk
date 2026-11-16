import { Buffer } from "buffer";
import { PublicKey, ComputeBudgetProgram, TransactionInstruction } from "@solana/web3.js";
import { type DevelopmentConfig } from "./config.js";
import { decodeJournalBatch } from "./journal.js";
import { deriveTradingAccount, deriveEventAuthority } from "./lev.js";
import { deriveSectorConfig, deriveWalletProfile, deriveSectorAuthority, deriveProductRegistry, deriveVaultTraderState, type UnsignedInstructionPlan } from "./lifecycle.js";
import { deriveRuleSet, deriveMarket } from "./purchase.js";
import { journalInstructions } from "./journal-instructions-generated.js";
import { compileUnsignedTransaction, type LookupTableInput, type UnsignedTransactionResult } from "./transaction.js";

export interface JournalInstructionAccounts {
  evaluator: PublicKey;
  trader: PublicKey;
  challengeId: bigint;
  rulesetVersion: number;
}
export type JournalInstructionKind = { kind: "PostJournal" } | { kind: "ReportFail"; reason: 0 | 1 };
export type EvaluatorBatchInput = JournalInstructionKind & {
  batchBytes: Uint8Array;
  markets: readonly number[];
  cuLimit: bigint;
  txFormat: "Legacy" | "V0Lookup";
};
export interface EvaluatorBatchPlan extends UnsignedInstructionPlan { txFormat: "Legacy" | "V0Lookup"; }

export function buildEvaluatorBatchPlan(config: DevelopmentConfig, accounts: JournalInstructionAccounts, input: EvaluatorBatchInput): EvaluatorBatchPlan {
  if (typeof input.cuLimit !== "bigint" || input.cuLimit < 1n || input.cuLimit > 1_400_000n) throw new RangeError("Invalid evaluator compute limit");
  if (input.txFormat !== "Legacy" && input.txFormat !== "V0Lookup") throw new Error("Invalid evaluator transaction format");
  if (input.kind !== "PostJournal" && input.kind !== "ReportFail") throw new Error("Invalid evaluator instruction kind");
  if (input.kind === "ReportFail" && input.reason !== 0 && input.reason !== 1) throw new RangeError("Invalid fail reason");
  if (input.markets.length > 8 || input.markets.some((value, index) => !Number.isSafeInteger(value) || value < 0 || value > 65535 || (index > 0 && value <= input.markets[index - 1]!))) throw new Error("Markets must be at most eight strictly ascending u16 values");
  const batch = decodeJournalBatch(input.batchBytes);
  if (batch.events.some(event => "market" in event && !input.markets.includes(event.market))) throw new Error("Evaluator market list omits an event market");
  const slots: Record<string, PublicKey> = {
    evaluator: accounts.evaluator, trading_account: deriveTradingAccount(config, accounts.trader, accounts.challengeId)[0],
    config: deriveSectorConfig(config)[0], ruleset: deriveRuleSet(config, accounts.rulesetVersion)[0], wallet: deriveWalletProfile(config, accounts.trader)[0],
    sector_authority: deriveSectorAuthority(config)[0], vault_program: config.vaultProgramId, product_registry: deriveProductRegistry(config)[0],
    vault_trader_state: deriveVaultTraderState(config, accounts.trader, accounts.challengeId)[0], event_authority: deriveEventAuthority(config)[0], program: config.levProgramId,
  };
  const definition = input.kind === "PostJournal" ? journalInstructions.post_journal : journalInstructions.report_fail;
  const keys = definition.accounts.map(account => {
    const pubkey = slots[account.name];
    if (!pubkey) throw new Error("Missing journal account");
    return { pubkey, isSigner: "signer" in account && account.signer, isWritable: "writable" in account && account.writable };
  });
  keys.push(...input.markets.map(market => ({ pubkey: deriveMarket(config, market)[0], isSigner: false, isWritable: false })));
  const data = Buffer.alloc(12 + input.batchBytes.length + (input.kind === "ReportFail" ? 1 : 0));
  data.set(definition.discriminator); data.writeUInt32LE(input.batchBytes.length, 8); data.set(input.batchBytes, 12);
  if (input.kind === "ReportFail") data[data.length - 1] = input.reason;
  const computeUnitLimit = Number(input.cuLimit);
  return { instructions: [ComputeBudgetProgram.setComputeUnitLimit({ units: computeUnitLimit }), new TransactionInstruction({ programId: config.levProgramId, keys, data })], requiredSigners: [accounts.evaluator], computeUnitLimit, txFormat: input.txFormat };
}

export function compileEvaluatorBatch(config: DevelopmentConfig, accounts: JournalInstructionAccounts, input: EvaluatorBatchInput, transaction: { recentBlockhash: string; priorityFeeMicroLamports?: bigint; lookupTables?: readonly LookupTableInput[] }): UnsignedTransactionResult {
  const plan = buildEvaluatorBatchPlan(config, accounts, input);
  return compileUnsignedTransaction(config, { ...transaction, feePayer: accounts.evaluator, instructions: plan.instructions.slice(1), computeUnitLimit: plan.computeUnitLimit, format: plan.txFormat === "Legacy" ? "legacy" : "v0" });
}
