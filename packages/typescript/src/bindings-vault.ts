import { PublicKey, TransactionInstruction } from "@solana/web3.js";
import { Buffer } from "buffer";
import { Reader, DecodeError } from "./wire.js";
import { Writer } from "./journal-wire.js";
import { type DevelopmentConfig, validateDevelopmentConfig } from "./config.js";
import { type BindingOptions, readVector, readBoundedBytes, writeCount, writeBytes, writePublicKey, validateOptions, accountMeta } from "./bindings.js";
export interface BondCapTracker {
depositor: PublicKey;
openPrincipalTotal: bigint;
nextDepositIndex: bigint;
bump: number;
}
export function readBondCapTracker(reader: Reader): BondCapTracker { return {
depositor: reader.pubkey(),
openPrincipalTotal: reader.u64(),
nextDepositIndex: reader.u64(),
bump: reader.u8(),
}; }
export function writeBondCapTracker(writer: Writer, value: BondCapTracker): void {
writePublicKey(writer, value.depositor);
writer.u64(value.openPrincipalTotal);
writer.u64(value.nextDepositIndex);
writer.u8(value.bump);
}
export interface BondPosition {
depositor: PublicKey;
depositIndex: bigint;
mint: PublicKey;
principal: bigint;
term: BondTerm;
interestBps: number;
createdAt: bigint;
bump: number;
}
export function readBondPosition(reader: Reader): BondPosition { return {
depositor: reader.pubkey(),
depositIndex: reader.u64(),
mint: reader.pubkey(),
principal: reader.u64(),
term: readBondTerm(reader),
interestBps: reader.u16(),
createdAt: reader.i64(),
bump: reader.u8(),
}; }
export function writeBondPosition(writer: Writer, value: BondPosition): void {
writePublicKey(writer, value.depositor);
writer.u64(value.depositIndex);
writePublicKey(writer, value.mint);
writer.u64(value.principal);
writeBondTerm(writer, value.term);
writer.u16(value.interestBps);
writer.i64(value.createdAt);
writer.u8(value.bump);
}
export type BondTerm = "SixMonths" | "NineMonths";
export function readBondTerm(reader: Reader): BondTerm { const value = reader.u8(); switch (value) {
case 0: return "SixMonths";
case 1: return "NineMonths";
default: throw new DecodeError("InvalidValue"); } }
export function writeBondTerm(writer: Writer, value: BondTerm): void { switch (value) {
case "SixMonths": writer.u8(0); break;
case "NineMonths": writer.u8(1); break;
default: throw new RangeError("Invalid enum"); } }
export interface ChallengeSize {
size: bigint;
cost: bigint;
}
export function readChallengeSize(reader: Reader): ChallengeSize { return {
size: reader.u64(),
cost: reader.u64(),
}; }
export function writeChallengeSize(writer: Writer, value: ChallengeSize): void {
writer.u64(value.size);
writer.u64(value.cost);
}
export interface PayoutClaim {
traderWallet: PublicKey;
traderState: PublicKey;
productProgramId: PublicKey;
requestId: bigint;
owed: bigint;
createdInCycle: bigint;
lastSettledCycle: bigint;
kind: number;
bump: number;
}
export function readPayoutClaim(reader: Reader): PayoutClaim { return {
traderWallet: reader.pubkey(),
traderState: reader.pubkey(),
productProgramId: reader.pubkey(),
requestId: reader.u64(),
owed: reader.u64(),
createdInCycle: reader.u64(),
lastSettledCycle: reader.u64(),
kind: reader.u8(),
bump: reader.u8(),
}; }
export function writePayoutClaim(writer: Writer, value: PayoutClaim): void {
writePublicKey(writer, value.traderWallet);
writePublicKey(writer, value.traderState);
writePublicKey(writer, value.productProgramId);
writer.u64(value.requestId);
writer.u64(value.owed);
writer.u64(value.createdInCycle);
writer.u64(value.lastSettledCycle);
writer.u8(value.kind);
writer.u8(value.bump);
}
export type PoolSide = "Usdc" | "Usdt";
export function readPoolSide(reader: Reader): PoolSide { const value = reader.u8(); switch (value) {
case 0: return "Usdc";
case 1: return "Usdt";
default: throw new DecodeError("InvalidValue"); } }
export function writePoolSide(writer: Writer, value: PoolSide): void { switch (value) {
case "Usdc": writer.u8(0); break;
case "Usdt": writer.u8(1); break;
default: throw new RangeError("Invalid enum"); } }
export interface ProductRegistry {
productProgramId: PublicKey;
challengeSizes: ChallengeSize[];
feeSplitBps: number;
maxPayoutCount: bigint;
active: boolean;
totalRequestsEmitted: bigint;
resetPriceBps: number[];
pauseReason: number;
pausedSince: bigint;
totalPausedSecs: bigint;
totalRequestedAmount: bigint;
bump: number;
}
export function readProductRegistry(reader: Reader): ProductRegistry { return {
productProgramId: reader.pubkey(),
challengeSizes: readVector(reader, () => readChallengeSize(reader)),
feeSplitBps: reader.u16(),
maxPayoutCount: reader.u64(),
active: reader.bool(),
totalRequestsEmitted: reader.u64(),
resetPriceBps: readVector(reader, () => reader.u16()),
pauseReason: reader.u8(),
pausedSince: reader.i64(),
totalPausedSecs: reader.i64(),
totalRequestedAmount: reader.u64(),
bump: reader.u8(),
}; }
export function writeProductRegistry(writer: Writer, value: ProductRegistry): void {
writePublicKey(writer, value.productProgramId);
writeCount(writer, value.challengeSizes.length); for (const item of value.challengeSizes) { writeChallengeSize(writer, item); }
writer.u16(value.feeSplitBps);
writer.u64(value.maxPayoutCount);
writer.bool(value.active);
writer.u64(value.totalRequestsEmitted);
writeCount(writer, value.resetPriceBps.length); for (const item of value.resetPriceBps) { writer.u16(item); }
writer.u8(value.pauseReason);
writer.i64(value.pausedSince);
writer.i64(value.totalPausedSecs);
writer.u64(value.totalRequestedAmount);
writer.u8(value.bump);
}
export interface TraderState {
traderWallet: PublicKey;
productProgramId: PublicKey;
challengeId: bigint;
accountSize: bigint;
payoutCount: bigint;
status: TraderStatus;
lastActivityTimestamp: bigint;
pausedSecsSnapshot: bigint;
resetUsed: boolean;
bump: number;
}
export function readTraderState(reader: Reader): TraderState { return {
traderWallet: reader.pubkey(),
productProgramId: reader.pubkey(),
challengeId: reader.u64(),
accountSize: reader.u64(),
payoutCount: reader.u64(),
status: readTraderStatus(reader),
lastActivityTimestamp: reader.i64(),
pausedSecsSnapshot: reader.i64(),
resetUsed: reader.bool(),
bump: reader.u8(),
}; }
export function writeTraderState(writer: Writer, value: TraderState): void {
writePublicKey(writer, value.traderWallet);
writePublicKey(writer, value.productProgramId);
writer.u64(value.challengeId);
writer.u64(value.accountSize);
writer.u64(value.payoutCount);
writeTraderStatus(writer, value.status);
writer.i64(value.lastActivityTimestamp);
writer.i64(value.pausedSecsSnapshot);
writer.bool(value.resetUsed);
writer.u8(value.bump);
}
export type TraderStatus = "Active" | "Graduated" | "Failed" | "Abandoned";
export function readTraderStatus(reader: Reader): TraderStatus { const value = reader.u8(); switch (value) {
case 0: return "Active";
case 1: return "Graduated";
case 2: return "Failed";
case 3: return "Abandoned";
default: throw new DecodeError("InvalidValue"); } }
export function writeTraderStatus(writer: Writer, value: TraderStatus): void { switch (value) {
case "Active": writer.u8(0); break;
case "Graduated": writer.u8(1); break;
case "Failed": writer.u8(2); break;
case "Abandoned": writer.u8(3); break;
default: throw new RangeError("Invalid enum"); } }
export interface VaultState {
usdcMint: PublicKey;
usdtMint: PublicKey;
usdcPool: PublicKey;
usdtPool: PublicKey;
sl8Wallet: PublicKey;
usdcFloor: bigint;
usdtFloor: bigint;
floorUpdatedAt: bigint;
openClaimsCount: bigint;
openClaimsTotal: bigint;
marketingWithdrawnUsdc: bigint;
marketingWithdrawnUsdt: bigint;
bondPrincipalOpenTotal: bigint;
bondWithdrawalFeesRetained: bigint;
cycleId: bigint;
cycleStartedAt: bigint;
cycleActive: boolean;
cycleOwedSnapshot: bigint;
cycleAvailableSnapshot: bigint;
cycleEligibleCount: bigint;
cycleProcessedCount: bigint;
bump: number;
}
export function readVaultState(reader: Reader): VaultState { return {
usdcMint: reader.pubkey(),
usdtMint: reader.pubkey(),
usdcPool: reader.pubkey(),
usdtPool: reader.pubkey(),
sl8Wallet: reader.pubkey(),
usdcFloor: reader.u64(),
usdtFloor: reader.u64(),
floorUpdatedAt: reader.i64(),
openClaimsCount: reader.u64(),
openClaimsTotal: reader.u64(),
marketingWithdrawnUsdc: reader.u64(),
marketingWithdrawnUsdt: reader.u64(),
bondPrincipalOpenTotal: reader.u64(),
bondWithdrawalFeesRetained: reader.u64(),
cycleId: reader.u64(),
cycleStartedAt: reader.i64(),
cycleActive: reader.bool(),
cycleOwedSnapshot: reader.u64(),
cycleAvailableSnapshot: reader.u64(),
cycleEligibleCount: reader.u64(),
cycleProcessedCount: reader.u64(),
bump: reader.u8(),
}; }
export function writeVaultState(writer: Writer, value: VaultState): void {
writePublicKey(writer, value.usdcMint);
writePublicKey(writer, value.usdtMint);
writePublicKey(writer, value.usdcPool);
writePublicKey(writer, value.usdtPool);
writePublicKey(writer, value.sl8Wallet);
writer.u64(value.usdcFloor);
writer.u64(value.usdtFloor);
writer.i64(value.floorUpdatedAt);
writer.u64(value.openClaimsCount);
writer.u64(value.openClaimsTotal);
writer.u64(value.marketingWithdrawnUsdc);
writer.u64(value.marketingWithdrawnUsdt);
writer.u64(value.bondPrincipalOpenTotal);
writer.u64(value.bondWithdrawalFeesRetained);
writer.u64(value.cycleId);
writer.i64(value.cycleStartedAt);
writer.bool(value.cycleActive);
writer.u64(value.cycleOwedSnapshot);
writer.u64(value.cycleAvailableSnapshot);
writer.u64(value.cycleEligibleCount);
writer.u64(value.cycleProcessedCount);
writer.u8(value.bump);
}
export interface AdminWithdrawMarketingFundsInstructionArgs {
pool: PoolSide;
amount: bigint;
}
export function readAdminWithdrawMarketingFundsInstructionArgs(reader: Reader): AdminWithdrawMarketingFundsInstructionArgs { return {
pool: readPoolSide(reader),
amount: reader.u64(),
}; }
export function writeAdminWithdrawMarketingFundsInstructionArgs(writer: Writer, value: AdminWithdrawMarketingFundsInstructionArgs): void {
writePoolSide(writer, value.pool);
writer.u64(value.amount);
}
export interface AdminWithdrawMarketingFundsAccounts {
sl8Admin: PublicKey;
rovAdmin: PublicKey;
vaultState: PublicKey;
mint: PublicKey;
poolTokenAccount: PublicKey;
sl8TokenAccount: PublicKey;
tokenProgram: PublicKey;
}
export function buildAdminWithdrawMarketingFundsInstruction(config: DevelopmentConfig, accounts: AdminWithdrawMarketingFundsAccounts, args: AdminWithdrawMarketingFundsInstructionArgs, options: BindingOptions = {}): TransactionInstruction {
validateDevelopmentConfig(config);
validateOptions("vault", "admin_withdraw_marketing_funds", options);
if (!accounts.rovAdmin.equals(new PublicKey("RovSQZxURnNgNkf7WkzRJTnhSBuN6tdfG2CQxp3rzKZ"))) throw new DecodeError("InvalidAddress");
if (!accounts.tokenProgram.equals(new PublicKey("TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA"))) throw new DecodeError("InvalidAddress");
const writer = new Writer();
writer.fixed(Uint8Array.from([149, 0, 251, 20, 103, 248, 17, 186]), 8); writeAdminWithdrawMarketingFundsInstructionArgs(writer, args);
const keys = [
accountMeta(accounts.sl8Admin, true, false),
accountMeta(accounts.rovAdmin, true, false),
accountMeta(accounts.vaultState, false, true),
accountMeta(accounts.mint, false, false),
accountMeta(accounts.poolTokenAccount, false, true),
accountMeta(accounts.sl8TokenAccount, false, true),
accountMeta(accounts.tokenProgram, false, false),
]; keys.push(...(options.remainingAccounts ?? []));
return new TransactionInstruction({ programId: config.vaultProgramId, keys, data: Buffer.from(writer.finish()) }); }
export interface BeginHeartbeatInstructionArgs {
}
export function readBeginHeartbeatInstructionArgs(_reader: Reader): BeginHeartbeatInstructionArgs { return {
}; }
export function writeBeginHeartbeatInstructionArgs(_writer: Writer, _value: BeginHeartbeatInstructionArgs): void {
}
export interface BeginHeartbeatAccounts {
caller: PublicKey;
vaultState: PublicKey;
usdcPool: PublicKey;
usdtPool: PublicKey;
}
export function buildBeginHeartbeatInstruction(config: DevelopmentConfig, accounts: BeginHeartbeatAccounts, args: BeginHeartbeatInstructionArgs, options: BindingOptions = {}): TransactionInstruction {
validateDevelopmentConfig(config);
validateOptions("vault", "begin_heartbeat", options);
const writer = new Writer();
writer.fixed(Uint8Array.from([38, 124, 157, 86, 152, 121, 160, 149]), 8); writeBeginHeartbeatInstructionArgs(writer, args);
const keys = [
accountMeta(accounts.caller, true, false),
accountMeta(accounts.vaultState, false, true),
accountMeta(accounts.usdcPool, false, false),
accountMeta(accounts.usdtPool, false, false),
]; keys.push(...(options.remainingAccounts ?? []));
return new TransactionInstruction({ programId: config.vaultProgramId, keys, data: Buffer.from(writer.finish()) }); }
export interface DepositBondInstructionArgs {
depositIndex: bigint;
principal: bigint;
term: BondTerm;
}
export function readDepositBondInstructionArgs(reader: Reader): DepositBondInstructionArgs { return {
depositIndex: reader.u64(),
principal: reader.u64(),
term: readBondTerm(reader),
}; }
export function writeDepositBondInstructionArgs(writer: Writer, value: DepositBondInstructionArgs): void {
writer.u64(value.depositIndex);
writer.u64(value.principal);
writeBondTerm(writer, value.term);
}
export interface DepositBondAccounts {
depositor: PublicKey;
vaultState: PublicKey;
depositorTokenAccount: PublicKey;
mint: PublicKey;
poolTokenAccount: PublicKey;
sl8TokenAccount: PublicKey;
bondPosition: PublicKey;
bondCapTracker: PublicKey;
tokenProgram: PublicKey;
systemProgram: PublicKey;
}
export function buildDepositBondInstruction(config: DevelopmentConfig, accounts: DepositBondAccounts, args: DepositBondInstructionArgs, options: BindingOptions = {}): TransactionInstruction {
validateDevelopmentConfig(config);
validateOptions("vault", "deposit_bond", options);
if (!accounts.tokenProgram.equals(new PublicKey("TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA"))) throw new DecodeError("InvalidAddress");
if (!accounts.systemProgram.equals(new PublicKey("11111111111111111111111111111111"))) throw new DecodeError("InvalidAddress");
const writer = new Writer();
writer.fixed(Uint8Array.from([120, 89, 18, 253, 112, 125, 87, 255]), 8); writeDepositBondInstructionArgs(writer, args);
const keys = [
accountMeta(accounts.depositor, true, true),
accountMeta(accounts.vaultState, false, true),
accountMeta(accounts.depositorTokenAccount, false, true),
accountMeta(accounts.mint, false, false),
accountMeta(accounts.poolTokenAccount, false, true),
accountMeta(accounts.sl8TokenAccount, false, true),
accountMeta(accounts.bondPosition, false, true),
accountMeta(accounts.bondCapTracker, false, true),
accountMeta(accounts.tokenProgram, false, false),
accountMeta(accounts.systemProgram, false, false),
]; keys.push(...(options.remainingAccounts ?? []));
return new TransactionInstruction({ programId: config.vaultProgramId, keys, data: Buffer.from(writer.finish()) }); }
export interface DepositFeeInstructionArgs {
amount: bigint;
productProgramId: PublicKey;
challengeId: bigint;
traderWallet: PublicKey;
accountSize: bigint;
}
export function readDepositFeeInstructionArgs(reader: Reader): DepositFeeInstructionArgs { return {
amount: reader.u64(),
productProgramId: reader.pubkey(),
challengeId: reader.u64(),
traderWallet: reader.pubkey(),
accountSize: reader.u64(),
}; }
export function writeDepositFeeInstructionArgs(writer: Writer, value: DepositFeeInstructionArgs): void {
writer.u64(value.amount);
writePublicKey(writer, value.productProgramId);
writer.u64(value.challengeId);
writePublicKey(writer, value.traderWallet);
writer.u64(value.accountSize);
}
export interface DepositFeeAccounts {
sectorAuthority: PublicKey;
productRegistry: PublicKey;
traderState: PublicKey;
payer: PublicKey;
systemProgram: PublicKey;
vaultState: PublicKey;
trader: PublicKey;
traderTokenAccount: PublicKey;
mint: PublicKey;
poolTokenAccount: PublicKey;
sl8TokenAccount: PublicKey;
tokenProgram: PublicKey;
}
export function buildDepositFeeInstruction(config: DevelopmentConfig, accounts: DepositFeeAccounts, args: DepositFeeInstructionArgs, options: BindingOptions = {}): TransactionInstruction {
validateDevelopmentConfig(config);
validateOptions("vault", "deposit_fee", options);
if (!accounts.systemProgram.equals(new PublicKey("11111111111111111111111111111111"))) throw new DecodeError("InvalidAddress");
if (!accounts.tokenProgram.equals(new PublicKey("TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA"))) throw new DecodeError("InvalidAddress");
const writer = new Writer();
writer.fixed(Uint8Array.from([11, 51, 105, 140, 198, 229, 7, 77]), 8); writeDepositFeeInstructionArgs(writer, args);
const keys = [
accountMeta(accounts.sectorAuthority, true, false),
accountMeta(accounts.productRegistry, false, true),
accountMeta(accounts.traderState, false, true),
accountMeta(accounts.payer, true, true),
accountMeta(accounts.systemProgram, false, false),
accountMeta(accounts.vaultState, false, false),
accountMeta(accounts.trader, true, false),
accountMeta(accounts.traderTokenAccount, false, true),
accountMeta(accounts.mint, false, false),
accountMeta(accounts.poolTokenAccount, false, true),
accountMeta(accounts.sl8TokenAccount, false, true),
accountMeta(accounts.tokenProgram, false, false),
]; keys.push(...(options.remainingAccounts ?? []));
return new TransactionInstruction({ programId: config.vaultProgramId, keys, data: Buffer.from(writer.finish()) }); }
export interface DepositResetInstructionArgs {
amount: bigint;
traderWallet: PublicKey;
productProgramId: PublicKey;
prevChallengeId: bigint;
newChallengeId: bigint;
resetPhase: number;
}
export function readDepositResetInstructionArgs(reader: Reader): DepositResetInstructionArgs { return {
amount: reader.u64(),
traderWallet: reader.pubkey(),
productProgramId: reader.pubkey(),
prevChallengeId: reader.u64(),
newChallengeId: reader.u64(),
resetPhase: reader.u8(),
}; }
export function writeDepositResetInstructionArgs(writer: Writer, value: DepositResetInstructionArgs): void {
writer.u64(value.amount);
writePublicKey(writer, value.traderWallet);
writePublicKey(writer, value.productProgramId);
writer.u64(value.prevChallengeId);
writer.u64(value.newChallengeId);
writer.u8(value.resetPhase);
}
export interface DepositResetAccounts {
sectorAuthority: PublicKey;
productRegistry: PublicKey;
prevTraderState: PublicKey;
newTraderState: PublicKey;
payer: PublicKey;
systemProgram: PublicKey;
vaultState: PublicKey;
trader: PublicKey;
traderTokenAccount: PublicKey;
mint: PublicKey;
poolTokenAccount: PublicKey;
sl8TokenAccount: PublicKey;
tokenProgram: PublicKey;
}
export function buildDepositResetInstruction(config: DevelopmentConfig, accounts: DepositResetAccounts, args: DepositResetInstructionArgs, options: BindingOptions = {}): TransactionInstruction {
validateDevelopmentConfig(config);
validateOptions("vault", "deposit_reset", options);
if (!accounts.systemProgram.equals(new PublicKey("11111111111111111111111111111111"))) throw new DecodeError("InvalidAddress");
if (!accounts.tokenProgram.equals(new PublicKey("TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA"))) throw new DecodeError("InvalidAddress");
const writer = new Writer();
writer.fixed(Uint8Array.from([25, 27, 129, 85, 180, 120, 189, 155]), 8); writeDepositResetInstructionArgs(writer, args);
const keys = [
accountMeta(accounts.sectorAuthority, true, false),
accountMeta(accounts.productRegistry, false, true),
accountMeta(accounts.prevTraderState, false, true),
accountMeta(accounts.newTraderState, false, true),
accountMeta(accounts.payer, true, true),
accountMeta(accounts.systemProgram, false, false),
accountMeta(accounts.vaultState, false, false),
accountMeta(accounts.trader, true, false),
accountMeta(accounts.traderTokenAccount, false, true),
accountMeta(accounts.mint, false, false),
accountMeta(accounts.poolTokenAccount, false, true),
accountMeta(accounts.sl8TokenAccount, false, true),
accountMeta(accounts.tokenProgram, false, false),
]; keys.push(...(options.remainingAccounts ?? []));
return new TransactionInstruction({ programId: config.vaultProgramId, keys, data: Buffer.from(writer.finish()) }); }
export interface FinalizeHeartbeatInstructionArgs {
}
export function readFinalizeHeartbeatInstructionArgs(_reader: Reader): FinalizeHeartbeatInstructionArgs { return {
}; }
export function writeFinalizeHeartbeatInstructionArgs(_writer: Writer, _value: FinalizeHeartbeatInstructionArgs): void {
}
export interface FinalizeHeartbeatAccounts {
caller: PublicKey;
vaultState: PublicKey;
usdcPool: PublicKey;
usdtPool: PublicKey;
}
export function buildFinalizeHeartbeatInstruction(config: DevelopmentConfig, accounts: FinalizeHeartbeatAccounts, args: FinalizeHeartbeatInstructionArgs, options: BindingOptions = {}): TransactionInstruction {
validateDevelopmentConfig(config);
validateOptions("vault", "finalize_heartbeat", options);
const writer = new Writer();
writer.fixed(Uint8Array.from([53, 156, 100, 192, 145, 238, 80, 255]), 8); writeFinalizeHeartbeatInstructionArgs(writer, args);
const keys = [
accountMeta(accounts.caller, true, false),
accountMeta(accounts.vaultState, false, true),
accountMeta(accounts.usdcPool, false, false),
accountMeta(accounts.usdtPool, false, false),
]; keys.push(...(options.remainingAccounts ?? []));
return new TransactionInstruction({ programId: config.vaultProgramId, keys, data: Buffer.from(writer.finish()) }); }
export interface FlagTraderFailedInstructionArgs {
traderWallet: PublicKey;
productProgramId: PublicKey;
challengeId: bigint;
}
export function readFlagTraderFailedInstructionArgs(reader: Reader): FlagTraderFailedInstructionArgs { return {
traderWallet: reader.pubkey(),
productProgramId: reader.pubkey(),
challengeId: reader.u64(),
}; }
export function writeFlagTraderFailedInstructionArgs(writer: Writer, value: FlagTraderFailedInstructionArgs): void {
writePublicKey(writer, value.traderWallet);
writePublicKey(writer, value.productProgramId);
writer.u64(value.challengeId);
}
export interface FlagTraderFailedAccounts {
sectorAuthority: PublicKey;
productRegistry: PublicKey;
traderState: PublicKey;
}
export function buildFlagTraderFailedInstruction(config: DevelopmentConfig, accounts: FlagTraderFailedAccounts, args: FlagTraderFailedInstructionArgs, options: BindingOptions = {}): TransactionInstruction {
validateDevelopmentConfig(config);
validateOptions("vault", "flag_trader_failed", options);
const writer = new Writer();
writer.fixed(Uint8Array.from([60, 230, 114, 103, 27, 235, 37, 129]), 8); writeFlagTraderFailedInstructionArgs(writer, args);
const keys = [
accountMeta(accounts.sectorAuthority, true, false),
accountMeta(accounts.productRegistry, false, false),
accountMeta(accounts.traderState, false, true),
]; keys.push(...(options.remainingAccounts ?? []));
return new TransactionInstruction({ programId: config.vaultProgramId, keys, data: Buffer.from(writer.finish()) }); }
export interface InitVaultInstructionArgs {
usdcMint: PublicKey;
usdtMint: PublicKey;
}
export function readInitVaultInstructionArgs(reader: Reader): InitVaultInstructionArgs { return {
usdcMint: reader.pubkey(),
usdtMint: reader.pubkey(),
}; }
export function writeInitVaultInstructionArgs(writer: Writer, value: InitVaultInstructionArgs): void {
writePublicKey(writer, value.usdcMint);
writePublicKey(writer, value.usdtMint);
}
export interface InitVaultAccounts {
sl8Admin: PublicKey;
rovAdmin: PublicKey;
vaultState: PublicKey;
usdcMint: PublicKey;
usdtMint: PublicKey;
usdcPool: PublicKey;
usdtPool: PublicKey;
tokenProgram: PublicKey;
systemProgram: PublicKey;
}
export function buildInitVaultInstruction(config: DevelopmentConfig, accounts: InitVaultAccounts, args: InitVaultInstructionArgs, options: BindingOptions = {}): TransactionInstruction {
validateDevelopmentConfig(config);
validateOptions("vault", "init_vault", options);
if (!accounts.rovAdmin.equals(new PublicKey("RovSQZxURnNgNkf7WkzRJTnhSBuN6tdfG2CQxp3rzKZ"))) throw new DecodeError("InvalidAddress");
if (!accounts.tokenProgram.equals(new PublicKey("TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA"))) throw new DecodeError("InvalidAddress");
if (!accounts.systemProgram.equals(new PublicKey("11111111111111111111111111111111"))) throw new DecodeError("InvalidAddress");
const writer = new Writer();
writer.fixed(Uint8Array.from([77, 79, 85, 150, 33, 217, 52, 106]), 8); writeInitVaultInstructionArgs(writer, args);
const keys = [
accountMeta(accounts.sl8Admin, true, true),
accountMeta(accounts.rovAdmin, true, false),
accountMeta(accounts.vaultState, false, true),
accountMeta(accounts.usdcMint, false, false),
accountMeta(accounts.usdtMint, false, false),
accountMeta(accounts.usdcPool, false, true),
accountMeta(accounts.usdtPool, false, true),
accountMeta(accounts.tokenProgram, false, false),
accountMeta(accounts.systemProgram, false, false),
]; keys.push(...(options.remainingAccounts ?? []));
return new TransactionInstruction({ programId: config.vaultProgramId, keys, data: Buffer.from(writer.finish()) }); }
export interface MarkAbandonedInstructionArgs {
traderWallet: PublicKey;
productProgramId: PublicKey;
challengeId: bigint;
}
export function readMarkAbandonedInstructionArgs(reader: Reader): MarkAbandonedInstructionArgs { return {
traderWallet: reader.pubkey(),
productProgramId: reader.pubkey(),
challengeId: reader.u64(),
}; }
export function writeMarkAbandonedInstructionArgs(writer: Writer, value: MarkAbandonedInstructionArgs): void {
writePublicKey(writer, value.traderWallet);
writePublicKey(writer, value.productProgramId);
writer.u64(value.challengeId);
}
export interface MarkAbandonedAccounts {
caller: PublicKey;
productRegistry: PublicKey;
traderState: PublicKey;
}
export function buildMarkAbandonedInstruction(config: DevelopmentConfig, accounts: MarkAbandonedAccounts, args: MarkAbandonedInstructionArgs, options: BindingOptions = {}): TransactionInstruction {
validateDevelopmentConfig(config);
validateOptions("vault", "mark_abandoned", options);
const writer = new Writer();
writer.fixed(Uint8Array.from([2, 20, 252, 203, 247, 72, 6, 175]), 8); writeMarkAbandonedInstructionArgs(writer, args);
const keys = [
accountMeta(accounts.caller, true, false),
accountMeta(accounts.productRegistry, false, false),
accountMeta(accounts.traderState, false, true),
]; keys.push(...(options.remainingAccounts ?? []));
return new TransactionInstruction({ programId: config.vaultProgramId, keys, data: Buffer.from(writer.finish()) }); }
export interface PauseProductInstructionArgs {
productProgramId: PublicKey;
}
export function readPauseProductInstructionArgs(reader: Reader): PauseProductInstructionArgs { return {
productProgramId: reader.pubkey(),
}; }
export function writePauseProductInstructionArgs(writer: Writer, value: PauseProductInstructionArgs): void {
writePublicKey(writer, value.productProgramId);
}
export interface PauseProductAccounts {
sl8Admin: PublicKey;
rovAdmin: PublicKey;
productRegistry: PublicKey;
}
export function buildPauseProductInstruction(config: DevelopmentConfig, accounts: PauseProductAccounts, args: PauseProductInstructionArgs, options: BindingOptions = {}): TransactionInstruction {
validateDevelopmentConfig(config);
validateOptions("vault", "pause_product", options);
if (!accounts.rovAdmin.equals(new PublicKey("RovSQZxURnNgNkf7WkzRJTnhSBuN6tdfG2CQxp3rzKZ"))) throw new DecodeError("InvalidAddress");
const writer = new Writer();
writer.fixed(Uint8Array.from([146, 44, 126, 129, 251, 223, 185, 185]), 8); writePauseProductInstructionArgs(writer, args);
const keys = [
accountMeta(accounts.sl8Admin, true, false),
accountMeta(accounts.rovAdmin, true, false),
accountMeta(accounts.productRegistry, false, true),
]; keys.push(...(options.remainingAccounts ?? []));
return new TransactionInstruction({ programId: config.vaultProgramId, keys, data: Buffer.from(writer.finish()) }); }
export interface ReactivateProductInstructionArgs {
productProgramId: PublicKey;
}
export function readReactivateProductInstructionArgs(reader: Reader): ReactivateProductInstructionArgs { return {
productProgramId: reader.pubkey(),
}; }
export function writeReactivateProductInstructionArgs(writer: Writer, value: ReactivateProductInstructionArgs): void {
writePublicKey(writer, value.productProgramId);
}
export interface ReactivateProductAccounts {
sl8Admin: PublicKey;
rovAdmin: PublicKey;
productRegistry: PublicKey;
}
export function buildReactivateProductInstruction(config: DevelopmentConfig, accounts: ReactivateProductAccounts, args: ReactivateProductInstructionArgs, options: BindingOptions = {}): TransactionInstruction {
validateDevelopmentConfig(config);
validateOptions("vault", "reactivate_product", options);
if (!accounts.rovAdmin.equals(new PublicKey("RovSQZxURnNgNkf7WkzRJTnhSBuN6tdfG2CQxp3rzKZ"))) throw new DecodeError("InvalidAddress");
const writer = new Writer();
writer.fixed(Uint8Array.from([111, 53, 231, 254, 125, 104, 3, 193]), 8); writeReactivateProductInstructionArgs(writer, args);
const keys = [
accountMeta(accounts.sl8Admin, true, false),
accountMeta(accounts.rovAdmin, true, false),
accountMeta(accounts.productRegistry, false, true),
]; keys.push(...(options.remainingAccounts ?? []));
return new TransactionInstruction({ programId: config.vaultProgramId, keys, data: Buffer.from(writer.finish()) }); }
export interface ReconcileProductInstructionArgs {
productProgramId: PublicKey;
}
export function readReconcileProductInstructionArgs(reader: Reader): ReconcileProductInstructionArgs { return {
productProgramId: reader.pubkey(),
}; }
export function writeReconcileProductInstructionArgs(writer: Writer, value: ReconcileProductInstructionArgs): void {
writePublicKey(writer, value.productProgramId);
}
export interface ReconcileProductAccounts {
caller: PublicKey;
productRegistry: PublicKey;
payoutTally: PublicKey;
}
export function buildReconcileProductInstruction(config: DevelopmentConfig, accounts: ReconcileProductAccounts, args: ReconcileProductInstructionArgs, options: BindingOptions = {}): TransactionInstruction {
validateDevelopmentConfig(config);
validateOptions("vault", "reconcile_product", options);
const writer = new Writer();
writer.fixed(Uint8Array.from([196, 97, 47, 23, 32, 65, 106, 50]), 8); writeReconcileProductInstructionArgs(writer, args);
const keys = [
accountMeta(accounts.caller, true, false),
accountMeta(accounts.productRegistry, false, true),
accountMeta(accounts.payoutTally, false, false),
]; keys.push(...(options.remainingAccounts ?? []));
return new TransactionInstruction({ programId: config.vaultProgramId, keys, data: Buffer.from(writer.finish()) }); }
export interface RecordActivityInstructionArgs {
traderWallet: PublicKey;
productProgramId: PublicKey;
challengeId: bigint;
}
export function readRecordActivityInstructionArgs(reader: Reader): RecordActivityInstructionArgs { return {
traderWallet: reader.pubkey(),
productProgramId: reader.pubkey(),
challengeId: reader.u64(),
}; }
export function writeRecordActivityInstructionArgs(writer: Writer, value: RecordActivityInstructionArgs): void {
writePublicKey(writer, value.traderWallet);
writePublicKey(writer, value.productProgramId);
writer.u64(value.challengeId);
}
export interface RecordActivityAccounts {
sectorAuthority: PublicKey;
productRegistry: PublicKey;
traderState: PublicKey;
}
export function buildRecordActivityInstruction(config: DevelopmentConfig, accounts: RecordActivityAccounts, args: RecordActivityInstructionArgs, options: BindingOptions = {}): TransactionInstruction {
validateDevelopmentConfig(config);
validateOptions("vault", "record_activity", options);
const writer = new Writer();
writer.fixed(Uint8Array.from([199, 86, 104, 65, 200, 211, 71, 50]), 8); writeRecordActivityInstructionArgs(writer, args);
const keys = [
accountMeta(accounts.sectorAuthority, true, false),
accountMeta(accounts.productRegistry, false, false),
accountMeta(accounts.traderState, false, true),
]; keys.push(...(options.remainingAccounts ?? []));
return new TransactionInstruction({ programId: config.vaultProgramId, keys, data: Buffer.from(writer.finish()) }); }
export interface RegisterProductInstructionArgs {
productProgramId: PublicKey;
feeSplitBps: number;
challengeSizes: ChallengeSize[];
maxPayoutCount: bigint;
resetPriceBps: number[];
}
export function readRegisterProductInstructionArgs(reader: Reader): RegisterProductInstructionArgs { return {
productProgramId: reader.pubkey(),
feeSplitBps: reader.u16(),
challengeSizes: readVector(reader, () => readChallengeSize(reader)),
maxPayoutCount: reader.u64(),
resetPriceBps: readVector(reader, () => reader.u16()),
}; }
export function writeRegisterProductInstructionArgs(writer: Writer, value: RegisterProductInstructionArgs): void {
writePublicKey(writer, value.productProgramId);
writer.u16(value.feeSplitBps);
writeCount(writer, value.challengeSizes.length); for (const item of value.challengeSizes) { writeChallengeSize(writer, item); }
writer.u64(value.maxPayoutCount);
writeCount(writer, value.resetPriceBps.length); for (const item of value.resetPriceBps) { writer.u16(item); }
}
export interface RegisterProductAccounts {
sl8Admin: PublicKey;
rovAdmin: PublicKey;
productRegistry: PublicKey;
systemProgram: PublicKey;
}
export function buildRegisterProductInstruction(config: DevelopmentConfig, accounts: RegisterProductAccounts, args: RegisterProductInstructionArgs, options: BindingOptions = {}): TransactionInstruction {
validateDevelopmentConfig(config);
validateOptions("vault", "register_product", options);
if (!accounts.rovAdmin.equals(new PublicKey("RovSQZxURnNgNkf7WkzRJTnhSBuN6tdfG2CQxp3rzKZ"))) throw new DecodeError("InvalidAddress");
if (!accounts.systemProgram.equals(new PublicKey("11111111111111111111111111111111"))) throw new DecodeError("InvalidAddress");
const writer = new Writer();
writer.fixed(Uint8Array.from([224, 97, 195, 220, 124, 218, 78, 43]), 8); writeRegisterProductInstructionArgs(writer, args);
const keys = [
accountMeta(accounts.sl8Admin, true, true),
accountMeta(accounts.rovAdmin, true, false),
accountMeta(accounts.productRegistry, false, true),
accountMeta(accounts.systemProgram, false, false),
]; keys.push(...(options.remainingAccounts ?? []));
return new TransactionInstruction({ programId: config.vaultProgramId, keys, data: Buffer.from(writer.finish()) }); }
export interface RequestBondPayoutInstructionArgs {
depositIndex: bigint;
}
export function readRequestBondPayoutInstructionArgs(reader: Reader): RequestBondPayoutInstructionArgs { return {
depositIndex: reader.u64(),
}; }
export function writeRequestBondPayoutInstructionArgs(writer: Writer, value: RequestBondPayoutInstructionArgs): void {
writer.u64(value.depositIndex);
}
export interface RequestBondPayoutAccounts {
depositor: PublicKey;
vaultState: PublicKey;
bondPosition: PublicKey;
bondCapTracker: PublicKey;
payoutClaim: PublicKey;
systemProgram: PublicKey;
}
export function buildRequestBondPayoutInstruction(config: DevelopmentConfig, accounts: RequestBondPayoutAccounts, args: RequestBondPayoutInstructionArgs, options: BindingOptions = {}): TransactionInstruction {
validateDevelopmentConfig(config);
validateOptions("vault", "request_bond_payout", options);
if (!accounts.systemProgram.equals(new PublicKey("11111111111111111111111111111111"))) throw new DecodeError("InvalidAddress");
const writer = new Writer();
writer.fixed(Uint8Array.from([5, 44, 214, 232, 231, 74, 97, 219]), 8); writeRequestBondPayoutInstructionArgs(writer, args);
const keys = [
accountMeta(accounts.depositor, true, true),
accountMeta(accounts.vaultState, false, true),
accountMeta(accounts.bondPosition, false, true),
accountMeta(accounts.bondCapTracker, false, true),
accountMeta(accounts.payoutClaim, false, true),
accountMeta(accounts.systemProgram, false, false),
]; keys.push(...(options.remainingAccounts ?? []));
return new TransactionInstruction({ programId: config.vaultProgramId, keys, data: Buffer.from(writer.finish()) }); }
export interface RequestPayoutInstructionArgs {
traderWallet: PublicKey;
amount: bigint;
productProgramId: PublicKey;
challengeId: bigint;
proposedRequestId: bigint;
}
export function readRequestPayoutInstructionArgs(reader: Reader): RequestPayoutInstructionArgs { return {
traderWallet: reader.pubkey(),
amount: reader.u64(),
productProgramId: reader.pubkey(),
challengeId: reader.u64(),
proposedRequestId: reader.u64(),
}; }
export function writeRequestPayoutInstructionArgs(writer: Writer, value: RequestPayoutInstructionArgs): void {
writePublicKey(writer, value.traderWallet);
writer.u64(value.amount);
writePublicKey(writer, value.productProgramId);
writer.u64(value.challengeId);
writer.u64(value.proposedRequestId);
}
export interface RequestPayoutAccounts {
sectorAuthority: PublicKey;
productRegistry: PublicKey;
traderState: PublicKey;
vaultState: PublicKey;
payoutClaim: PublicKey;
payer: PublicKey;
systemProgram: PublicKey;
}
export function buildRequestPayoutInstruction(config: DevelopmentConfig, accounts: RequestPayoutAccounts, args: RequestPayoutInstructionArgs, options: BindingOptions = {}): TransactionInstruction {
validateDevelopmentConfig(config);
validateOptions("vault", "request_payout", options);
if (!accounts.systemProgram.equals(new PublicKey("11111111111111111111111111111111"))) throw new DecodeError("InvalidAddress");
const writer = new Writer();
writer.fixed(Uint8Array.from([5, 176, 110, 197, 172, 177, 64, 200]), 8); writeRequestPayoutInstructionArgs(writer, args);
const keys = [
accountMeta(accounts.sectorAuthority, true, false),
accountMeta(accounts.productRegistry, false, true),
accountMeta(accounts.traderState, false, true),
accountMeta(accounts.vaultState, false, true),
accountMeta(accounts.payoutClaim, false, true),
accountMeta(accounts.payer, true, true),
accountMeta(accounts.systemProgram, false, false),
]; keys.push(...(options.remainingAccounts ?? []));
return new TransactionInstruction({ programId: config.vaultProgramId, keys, data: Buffer.from(writer.finish()) }); }
export interface SettleClaimsInstructionArgs {
}
export function readSettleClaimsInstructionArgs(_reader: Reader): SettleClaimsInstructionArgs { return {
}; }
export function writeSettleClaimsInstructionArgs(_writer: Writer, _value: SettleClaimsInstructionArgs): void {
}
export interface SettleClaimsAccounts {
caller: PublicKey;
vaultState: PublicKey;
usdcMint: PublicKey;
usdtMint: PublicKey;
usdcPool: PublicKey;
usdtPool: PublicKey;
tokenProgram: PublicKey;
}
export function buildSettleClaimsInstruction(config: DevelopmentConfig, accounts: SettleClaimsAccounts, args: SettleClaimsInstructionArgs, options: BindingOptions = {}): TransactionInstruction {
validateDevelopmentConfig(config);
validateOptions("vault", "settle_claims", options);
if (!accounts.tokenProgram.equals(new PublicKey("TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA"))) throw new DecodeError("InvalidAddress");
const writer = new Writer();
writer.fixed(Uint8Array.from([58, 91, 9, 15, 201, 59, 179, 94]), 8); writeSettleClaimsInstructionArgs(writer, args);
const keys = [
accountMeta(accounts.caller, true, true),
accountMeta(accounts.vaultState, false, true),
accountMeta(accounts.usdcMint, false, false),
accountMeta(accounts.usdtMint, false, false),
accountMeta(accounts.usdcPool, false, true),
accountMeta(accounts.usdtPool, false, true),
accountMeta(accounts.tokenProgram, false, false),
]; keys.push(...(options.remainingAccounts ?? []));
return new TransactionInstruction({ programId: config.vaultProgramId, keys, data: Buffer.from(writer.finish()) }); }
export interface UpdateProductConfigInstructionArgs {
productProgramId: PublicKey;
challengeSizes: ChallengeSize[];
feeSplitBps: number;
maxPayoutCount: bigint;
resetPriceBps: number[];
}
export function readUpdateProductConfigInstructionArgs(reader: Reader): UpdateProductConfigInstructionArgs { return {
productProgramId: reader.pubkey(),
challengeSizes: readVector(reader, () => readChallengeSize(reader)),
feeSplitBps: reader.u16(),
maxPayoutCount: reader.u64(),
resetPriceBps: readVector(reader, () => reader.u16()),
}; }
export function writeUpdateProductConfigInstructionArgs(writer: Writer, value: UpdateProductConfigInstructionArgs): void {
writePublicKey(writer, value.productProgramId);
writeCount(writer, value.challengeSizes.length); for (const item of value.challengeSizes) { writeChallengeSize(writer, item); }
writer.u16(value.feeSplitBps);
writer.u64(value.maxPayoutCount);
writeCount(writer, value.resetPriceBps.length); for (const item of value.resetPriceBps) { writer.u16(item); }
}
export interface UpdateProductConfigAccounts {
sl8Admin: PublicKey;
rovAdmin: PublicKey;
productRegistry: PublicKey;
}
export function buildUpdateProductConfigInstruction(config: DevelopmentConfig, accounts: UpdateProductConfigAccounts, args: UpdateProductConfigInstructionArgs, options: BindingOptions = {}): TransactionInstruction {
validateDevelopmentConfig(config);
validateOptions("vault", "update_product_config", options);
if (!accounts.rovAdmin.equals(new PublicKey("RovSQZxURnNgNkf7WkzRJTnhSBuN6tdfG2CQxp3rzKZ"))) throw new DecodeError("InvalidAddress");
const writer = new Writer();
writer.fixed(Uint8Array.from([148, 82, 249, 211, 243, 20, 93, 174]), 8); writeUpdateProductConfigInstructionArgs(writer, args);
const keys = [
accountMeta(accounts.sl8Admin, true, false),
accountMeta(accounts.rovAdmin, true, false),
accountMeta(accounts.productRegistry, false, true),
]; keys.push(...(options.remainingAccounts ?? []));
return new TransactionInstruction({ programId: config.vaultProgramId, keys, data: Buffer.from(writer.finish()) }); }
export type DecodedInstruction = { kind: "admin_withdraw_marketing_funds"; args: AdminWithdrawMarketingFundsInstructionArgs } | { kind: "begin_heartbeat"; args: BeginHeartbeatInstructionArgs } | { kind: "deposit_bond"; args: DepositBondInstructionArgs } | { kind: "deposit_fee"; args: DepositFeeInstructionArgs } | { kind: "deposit_reset"; args: DepositResetInstructionArgs } | { kind: "finalize_heartbeat"; args: FinalizeHeartbeatInstructionArgs } | { kind: "flag_trader_failed"; args: FlagTraderFailedInstructionArgs } | { kind: "init_vault"; args: InitVaultInstructionArgs } | { kind: "mark_abandoned"; args: MarkAbandonedInstructionArgs } | { kind: "pause_product"; args: PauseProductInstructionArgs } | { kind: "reactivate_product"; args: ReactivateProductInstructionArgs } | { kind: "reconcile_product"; args: ReconcileProductInstructionArgs } | { kind: "record_activity"; args: RecordActivityInstructionArgs } | { kind: "register_product"; args: RegisterProductInstructionArgs } | { kind: "request_bond_payout"; args: RequestBondPayoutInstructionArgs } | { kind: "request_payout"; args: RequestPayoutInstructionArgs } | { kind: "settle_claims"; args: SettleClaimsInstructionArgs } | { kind: "update_product_config"; args: UpdateProductConfigInstructionArgs };
export function decodeInstruction(config: DevelopmentConfig, program: PublicKey, data: Uint8Array): DecodedInstruction {
validateDevelopmentConfig(config);
if (!program.equals(config.vaultProgramId)) throw new DecodeError("WrongOwner");
const reader = new Reader(data); const discriminator = reader.take(8); let value: DecodedInstruction;
if ([149, 0, 251, 20, 103, 248, 17, 186].every((byte, index) => discriminator[index] === byte)) value = { kind: "admin_withdraw_marketing_funds", args: readAdminWithdrawMarketingFundsInstructionArgs(reader) };
else if ([38, 124, 157, 86, 152, 121, 160, 149].every((byte, index) => discriminator[index] === byte)) value = { kind: "begin_heartbeat", args: readBeginHeartbeatInstructionArgs(reader) };
else if ([120, 89, 18, 253, 112, 125, 87, 255].every((byte, index) => discriminator[index] === byte)) value = { kind: "deposit_bond", args: readDepositBondInstructionArgs(reader) };
else if ([11, 51, 105, 140, 198, 229, 7, 77].every((byte, index) => discriminator[index] === byte)) value = { kind: "deposit_fee", args: readDepositFeeInstructionArgs(reader) };
else if ([25, 27, 129, 85, 180, 120, 189, 155].every((byte, index) => discriminator[index] === byte)) value = { kind: "deposit_reset", args: readDepositResetInstructionArgs(reader) };
else if ([53, 156, 100, 192, 145, 238, 80, 255].every((byte, index) => discriminator[index] === byte)) value = { kind: "finalize_heartbeat", args: readFinalizeHeartbeatInstructionArgs(reader) };
else if ([60, 230, 114, 103, 27, 235, 37, 129].every((byte, index) => discriminator[index] === byte)) value = { kind: "flag_trader_failed", args: readFlagTraderFailedInstructionArgs(reader) };
else if ([77, 79, 85, 150, 33, 217, 52, 106].every((byte, index) => discriminator[index] === byte)) value = { kind: "init_vault", args: readInitVaultInstructionArgs(reader) };
else if ([2, 20, 252, 203, 247, 72, 6, 175].every((byte, index) => discriminator[index] === byte)) value = { kind: "mark_abandoned", args: readMarkAbandonedInstructionArgs(reader) };
else if ([146, 44, 126, 129, 251, 223, 185, 185].every((byte, index) => discriminator[index] === byte)) value = { kind: "pause_product", args: readPauseProductInstructionArgs(reader) };
else if ([111, 53, 231, 254, 125, 104, 3, 193].every((byte, index) => discriminator[index] === byte)) value = { kind: "reactivate_product", args: readReactivateProductInstructionArgs(reader) };
else if ([196, 97, 47, 23, 32, 65, 106, 50].every((byte, index) => discriminator[index] === byte)) value = { kind: "reconcile_product", args: readReconcileProductInstructionArgs(reader) };
else if ([199, 86, 104, 65, 200, 211, 71, 50].every((byte, index) => discriminator[index] === byte)) value = { kind: "record_activity", args: readRecordActivityInstructionArgs(reader) };
else if ([224, 97, 195, 220, 124, 218, 78, 43].every((byte, index) => discriminator[index] === byte)) value = { kind: "register_product", args: readRegisterProductInstructionArgs(reader) };
else if ([5, 44, 214, 232, 231, 74, 97, 219].every((byte, index) => discriminator[index] === byte)) value = { kind: "request_bond_payout", args: readRequestBondPayoutInstructionArgs(reader) };
else if ([5, 176, 110, 197, 172, 177, 64, 200].every((byte, index) => discriminator[index] === byte)) value = { kind: "request_payout", args: readRequestPayoutInstructionArgs(reader) };
else if ([58, 91, 9, 15, 201, 59, 179, 94].every((byte, index) => discriminator[index] === byte)) value = { kind: "settle_claims", args: readSettleClaimsInstructionArgs(reader) };
else if ([148, 82, 249, 211, 243, 20, 93, 174].every((byte, index) => discriminator[index] === byte)) value = { kind: "update_product_config", args: readUpdateProductConfigInstructionArgs(reader) };
else throw new DecodeError("InvalidDiscriminator"); reader.finish(); return value; }
