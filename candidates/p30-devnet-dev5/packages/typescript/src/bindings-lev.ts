import { PublicKey, TransactionInstruction } from "@solana/web3.js";
import { Buffer } from "buffer";
import { Reader, DecodeError } from "./wire.js";
import { Writer } from "./journal-wire.js";
import { type DevelopmentConfig, validateDevelopmentConfig } from "./config.js";
import { type BindingOptions, readVector, readBoundedBytes, writeCount, writeBytes, writePublicKey, validateOptions, accountMeta } from "./bindings.js";
export interface CreateMarketArgs {
marketId: number;
class: number;
params: MarketParams;
}
export function readCreateMarketArgs(reader: Reader): CreateMarketArgs { return {
marketId: reader.u16(),
class: reader.u8(),
params: readMarketParams(reader),
}; }
export function writeCreateMarketArgs(writer: Writer, value: CreateMarketArgs): void {
writer.u16(value.marketId);
writer.u8(value.class);
writeMarketParams(writer, value.params);
}
export interface InitConfigArgs {
evaluator: PublicKey;
vaultProgram: PublicKey;
sl8Wallet: PublicKey;
passDelaySecs: number;
maxPayoutPerWindow: bigint;
windowSecs: number;
}
export function readInitConfigArgs(reader: Reader): InitConfigArgs { return {
evaluator: reader.pubkey(),
vaultProgram: reader.pubkey(),
sl8Wallet: reader.pubkey(),
passDelaySecs: reader.u32(),
maxPayoutPerWindow: reader.u64(),
windowSecs: reader.u32(),
}; }
export function writeInitConfigArgs(writer: Writer, value: InitConfigArgs): void {
writePublicKey(writer, value.evaluator);
writePublicKey(writer, value.vaultProgram);
writePublicKey(writer, value.sl8Wallet);
writer.u32(value.passDelaySecs);
writer.u64(value.maxPayoutPerWindow);
writer.u32(value.windowSecs);
}
export interface MarketParams {
status: number;
feedId: Uint8Array;
maxAgeSecs: number;
qtyStep: bigint;
qtyMin: bigint;
maxNotionalUsd: bigint;
sessionCount: number;
sessions: Session[];
quoteConvMarket: number;
}
export function readMarketParams(reader: Reader): MarketParams { return {
status: reader.u8(),
feedId: reader.take(32),
maxAgeSecs: reader.u16(),
qtyStep: reader.u64(),
qtyMin: reader.u64(),
maxNotionalUsd: reader.u64(),
sessionCount: reader.u8(),
sessions: Array.from({ length: 6 }, () => readSession(reader)),
quoteConvMarket: reader.u16(),
}; }
export function writeMarketParams(writer: Writer, value: MarketParams): void {
writer.u8(value.status);
writer.fixed(value.feedId, 32);
writer.u16(value.maxAgeSecs);
writer.u64(value.qtyStep);
writer.u64(value.qtyMin);
writer.u64(value.maxNotionalUsd);
writer.u8(value.sessionCount);
if (value.sessions.length !== 6) throw new RangeError("Invalid array length"); for (const item of value.sessions) { writeSession(writer, item); }
writer.u16(value.quoteConvMarket);
}
export interface RuleSetArgs {
version: number;
feeBps: number;
tierCount: number;
ladderLen: number;
leverageX: number[];
holdingFeeE6: number[];
commissionE6: number[];
tierSize: bigint[];
tierCost: bigint[];
resetLadderBps: number[];
spreadE6: number[];
}
export function readRuleSetArgs(reader: Reader): RuleSetArgs { return {
version: reader.u16(),
feeBps: reader.u16(),
tierCount: reader.u8(),
ladderLen: reader.u8(),
leverageX: Array.from({ length: 8 }, () => reader.u16()),
holdingFeeE6: Array.from({ length: 8 }, () => reader.u32()),
commissionE6: Array.from({ length: 8 }, () => reader.u32()),
tierSize: Array.from({ length: 10 }, () => reader.u64()),
tierCost: Array.from({ length: 10 }, () => reader.u64()),
resetLadderBps: Array.from({ length: 5 }, () => reader.u16()),
spreadE6: Array.from({ length: 128 }, () => reader.u16()),
}; }
export function writeRuleSetArgs(writer: Writer, value: RuleSetArgs): void {
writer.u16(value.version);
writer.u16(value.feeBps);
writer.u8(value.tierCount);
writer.u8(value.ladderLen);
if (value.leverageX.length !== 8) throw new RangeError("Invalid array length"); for (const item of value.leverageX) { writer.u16(item); }
if (value.holdingFeeE6.length !== 8) throw new RangeError("Invalid array length"); for (const item of value.holdingFeeE6) { writer.u32(item); }
if (value.commissionE6.length !== 8) throw new RangeError("Invalid array length"); for (const item of value.commissionE6) { writer.u32(item); }
if (value.tierSize.length !== 10) throw new RangeError("Invalid array length"); for (const item of value.tierSize) { writer.u64(item); }
if (value.tierCost.length !== 10) throw new RangeError("Invalid array length"); for (const item of value.tierCost) { writer.u64(item); }
if (value.resetLadderBps.length !== 5) throw new RangeError("Invalid array length"); for (const item of value.resetLadderBps) { writer.u16(item); }
if (value.spreadE6.length !== 128) throw new RangeError("Invalid array length"); for (const item of value.spreadE6) { writer.u16(item); }
}
export interface Session {
startMin: number;
endMin: number;
}
export function readSession(reader: Reader): Session { return {
startMin: reader.u16(),
endMin: reader.u16(),
}; }
export function writeSession(writer: Writer, value: Session): void {
writer.u16(value.startMin);
writer.u16(value.endMin);
}
export interface UpdateMarketArgs {
marketId: number;
params: MarketParams;
}
export function readUpdateMarketArgs(reader: Reader): UpdateMarketArgs { return {
marketId: reader.u16(),
params: readMarketParams(reader),
}; }
export function writeUpdateMarketArgs(writer: Writer, value: UpdateMarketArgs): void {
writer.u16(value.marketId);
writeMarketParams(writer, value.params);
}
export interface BanWalletInstructionArgs {
trader: PublicKey;
evidenceHash: Uint8Array;
}
export function readBanWalletInstructionArgs(reader: Reader): BanWalletInstructionArgs { return {
trader: reader.pubkey(),
evidenceHash: reader.take(32),
}; }
export function writeBanWalletInstructionArgs(writer: Writer, value: BanWalletInstructionArgs): void {
writePublicKey(writer, value.trader);
writer.fixed(value.evidenceHash, 32);
}
export interface BanWalletAccounts {
payer: PublicKey;
config: PublicKey;
adminA: PublicKey;
adminB: PublicKey;
wallet: PublicKey;
systemProgram: PublicKey;
eventAuthority: PublicKey;
program: PublicKey;
}
export function buildBanWalletInstruction(config: DevelopmentConfig, accounts: BanWalletAccounts, args: BanWalletInstructionArgs, options: BindingOptions = {}): TransactionInstruction {
validateDevelopmentConfig(config);
validateOptions("lev", "ban_wallet", options);
if (!accounts.systemProgram.equals(new PublicKey("11111111111111111111111111111111"))) throw new DecodeError("InvalidAddress");
if ((options.adminApproval ?? "both") !== "both") throw new Error("Both admins required");
const writer = new Writer();
writer.fixed(Uint8Array.from([149, 17, 211, 245, 234, 34, 216, 70]), 8); writeBanWalletInstructionArgs(writer, args);
const keys = [
accountMeta(accounts.payer, true, true),
accountMeta(accounts.config, false, false),
accountMeta(accounts.adminA, options.adminApproval !== "adminB", false),
accountMeta(accounts.adminB, options.adminApproval !== "adminA", false),
accountMeta(accounts.wallet, false, true),
accountMeta(accounts.systemProgram, false, false),
accountMeta(accounts.eventAuthority, false, false),
accountMeta(accounts.program, false, false),
]; keys.push(...(options.remainingAccounts ?? []));
return new TransactionInstruction({ programId: config.levProgramId, keys, data: Buffer.from(writer.finish()) }); }
export interface CancelPassInstructionArgs {
}
export function readCancelPassInstructionArgs(_reader: Reader): CancelPassInstructionArgs { return {
}; }
export function writeCancelPassInstructionArgs(_writer: Writer, _value: CancelPassInstructionArgs): void {
}
export interface CancelPassAccounts {
trader: PublicKey;
tradingAccount: PublicKey;
eventAuthority: PublicKey;
program: PublicKey;
}
export function buildCancelPassInstruction(config: DevelopmentConfig, accounts: CancelPassAccounts, args: CancelPassInstructionArgs, options: BindingOptions = {}): TransactionInstruction {
validateDevelopmentConfig(config);
validateOptions("lev", "cancel_pass", options);
const writer = new Writer();
writer.fixed(Uint8Array.from([136, 162, 112, 3, 11, 224, 120, 151]), 8); writeCancelPassInstructionArgs(writer, args);
const keys = [
accountMeta(accounts.trader, true, false),
accountMeta(accounts.tradingAccount, false, true),
accountMeta(accounts.eventAuthority, false, false),
accountMeta(accounts.program, false, false),
]; keys.push(...(options.remainingAccounts ?? []));
return new TransactionInstruction({ programId: config.levProgramId, keys, data: Buffer.from(writer.finish()) }); }
export interface CloseAccountInstructionArgs {
}
export function readCloseAccountInstructionArgs(_reader: Reader): CloseAccountInstructionArgs { return {
}; }
export function writeCloseAccountInstructionArgs(_writer: Writer, _value: CloseAccountInstructionArgs): void {
}
export interface CloseAccountAccounts {
trader: PublicKey;
tradingAccount: PublicKey;
}
export function buildCloseAccountInstruction(config: DevelopmentConfig, accounts: CloseAccountAccounts, args: CloseAccountInstructionArgs, options: BindingOptions = {}): TransactionInstruction {
validateDevelopmentConfig(config);
validateOptions("lev", "close_account", options);
const writer = new Writer();
writer.fixed(Uint8Array.from([125, 255, 149, 14, 110, 34, 72, 24]), 8); writeCloseAccountInstructionArgs(writer, args);
const keys = [
accountMeta(accounts.trader, true, true),
accountMeta(accounts.tradingAccount, false, true),
]; keys.push(...(options.remainingAccounts ?? []));
return new TransactionInstruction({ programId: config.levProgramId, keys, data: Buffer.from(writer.finish()) }); }
export interface ConfirmPassInstructionArgs {
}
export function readConfirmPassInstructionArgs(_reader: Reader): ConfirmPassInstructionArgs { return {
}; }
export function writeConfirmPassInstructionArgs(_writer: Writer, _value: ConfirmPassInstructionArgs): void {
}
export interface ConfirmPassAccounts {
evaluator: PublicKey;
tradingAccount: PublicKey;
config: PublicKey;
eventAuthority: PublicKey;
program: PublicKey;
}
export function buildConfirmPassInstruction(config: DevelopmentConfig, accounts: ConfirmPassAccounts, args: ConfirmPassInstructionArgs, options: BindingOptions = {}): TransactionInstruction {
validateDevelopmentConfig(config);
validateOptions("lev", "confirm_pass", options);
const writer = new Writer();
writer.fixed(Uint8Array.from([164, 43, 219, 233, 11, 117, 244, 186]), 8); writeConfirmPassInstructionArgs(writer, args);
const keys = [
accountMeta(accounts.evaluator, true, false),
accountMeta(accounts.tradingAccount, false, true),
accountMeta(accounts.config, false, false),
accountMeta(accounts.eventAuthority, false, false),
accountMeta(accounts.program, false, false),
]; keys.push(...(options.remainingAccounts ?? []));
return new TransactionInstruction({ programId: config.levProgramId, keys, data: Buffer.from(writer.finish()) }); }
export interface CreateMarketInstructionArgs {
args: CreateMarketArgs;
}
export function readCreateMarketInstructionArgs(reader: Reader): CreateMarketInstructionArgs { return {
args: readCreateMarketArgs(reader),
}; }
export function writeCreateMarketInstructionArgs(writer: Writer, value: CreateMarketInstructionArgs): void {
writeCreateMarketArgs(writer, value.args);
}
export interface CreateMarketAccounts {
payer: PublicKey;
config: PublicKey;
adminA: PublicKey;
adminB: PublicKey;
market: PublicKey;
systemProgram: PublicKey;
eventAuthority: PublicKey;
program: PublicKey;
}
export function buildCreateMarketInstruction(config: DevelopmentConfig, accounts: CreateMarketAccounts, args: CreateMarketInstructionArgs, options: BindingOptions = {}): TransactionInstruction {
validateDevelopmentConfig(config);
validateOptions("lev", "create_market", options);
if (!accounts.systemProgram.equals(new PublicKey("11111111111111111111111111111111"))) throw new DecodeError("InvalidAddress");
const writer = new Writer();
writer.fixed(Uint8Array.from([103, 226, 97, 235, 200, 188, 251, 254]), 8); writeCreateMarketInstructionArgs(writer, args);
const keys = [
accountMeta(accounts.payer, true, true),
accountMeta(accounts.config, false, true),
accountMeta(accounts.adminA, options.adminApproval !== "adminB", false),
accountMeta(accounts.adminB, options.adminApproval !== "adminA", false),
accountMeta(accounts.market, false, true),
accountMeta(accounts.systemProgram, false, false),
accountMeta(accounts.eventAuthority, false, false),
accountMeta(accounts.program, false, false),
]; keys.push(...(options.remainingAccounts ?? []));
return new TransactionInstruction({ programId: config.levProgramId, keys, data: Buffer.from(writer.finish()) }); }
export interface CreateRulesetInstructionArgs {
args: RuleSetArgs;
}
export function readCreateRulesetInstructionArgs(reader: Reader): CreateRulesetInstructionArgs { return {
args: readRuleSetArgs(reader),
}; }
export function writeCreateRulesetInstructionArgs(writer: Writer, value: CreateRulesetInstructionArgs): void {
writeRuleSetArgs(writer, value.args);
}
export interface CreateRulesetAccounts {
payer: PublicKey;
config: PublicKey;
adminA: PublicKey;
adminB: PublicKey;
ruleset: PublicKey;
systemProgram: PublicKey;
eventAuthority: PublicKey;
program: PublicKey;
}
export function buildCreateRulesetInstruction(config: DevelopmentConfig, accounts: CreateRulesetAccounts, args: CreateRulesetInstructionArgs, options: BindingOptions = {}): TransactionInstruction {
validateDevelopmentConfig(config);
validateOptions("lev", "create_ruleset", options);
if (!accounts.systemProgram.equals(new PublicKey("11111111111111111111111111111111"))) throw new DecodeError("InvalidAddress");
if ((options.adminApproval ?? "both") !== "both") throw new Error("Both admins required");
const writer = new Writer();
writer.fixed(Uint8Array.from([123, 244, 242, 133, 232, 203, 73, 198]), 8); writeCreateRulesetInstructionArgs(writer, args);
const keys = [
accountMeta(accounts.payer, true, true),
accountMeta(accounts.config, false, true),
accountMeta(accounts.adminA, options.adminApproval !== "adminB", false),
accountMeta(accounts.adminB, options.adminApproval !== "adminA", false),
accountMeta(accounts.ruleset, false, true),
accountMeta(accounts.systemProgram, false, false),
accountMeta(accounts.eventAuthority, false, false),
accountMeta(accounts.program, false, false),
]; keys.push(...(options.remainingAccounts ?? []));
return new TransactionInstruction({ programId: config.levProgramId, keys, data: Buffer.from(writer.finish()) }); }
export interface FailForViolationInstructionArgs {
evidenceHash: Uint8Array;
}
export function readFailForViolationInstructionArgs(reader: Reader): FailForViolationInstructionArgs { return {
evidenceHash: reader.take(32),
}; }
export function writeFailForViolationInstructionArgs(writer: Writer, value: FailForViolationInstructionArgs): void {
writer.fixed(value.evidenceHash, 32);
}
export interface FailForViolationAccounts {
config: PublicKey;
adminA: PublicKey;
adminB: PublicKey;
tradingAccount: PublicKey;
wallet: PublicKey;
sectorAuthority: PublicKey;
vaultProgram: PublicKey;
productRegistry: PublicKey;
vaultTraderState: PublicKey;
eventAuthority: PublicKey;
program: PublicKey;
}
export function buildFailForViolationInstruction(config: DevelopmentConfig, accounts: FailForViolationAccounts, args: FailForViolationInstructionArgs, options: BindingOptions = {}): TransactionInstruction {
validateDevelopmentConfig(config);
validateOptions("lev", "fail_for_violation", options);
if ((options.adminApproval ?? "both") !== "both") throw new Error("Both admins required");
const writer = new Writer();
writer.fixed(Uint8Array.from([215, 146, 77, 206, 222, 132, 247, 211]), 8); writeFailForViolationInstructionArgs(writer, args);
const keys = [
accountMeta(accounts.config, false, false),
accountMeta(accounts.adminA, options.adminApproval !== "adminB", false),
accountMeta(accounts.adminB, options.adminApproval !== "adminA", false),
accountMeta(accounts.tradingAccount, false, true),
accountMeta(accounts.wallet, false, true),
accountMeta(accounts.sectorAuthority, false, false),
accountMeta(accounts.vaultProgram, false, false),
accountMeta(accounts.productRegistry, false, false),
accountMeta(accounts.vaultTraderState, false, true),
accountMeta(accounts.eventAuthority, false, false),
accountMeta(accounts.program, false, false),
]; keys.push(...(options.remainingAccounts ?? []));
return new TransactionInstruction({ programId: config.levProgramId, keys, data: Buffer.from(writer.finish()) }); }
export interface FinalizePassInstructionArgs {
}
export function readFinalizePassInstructionArgs(_reader: Reader): FinalizePassInstructionArgs { return {
}; }
export function writeFinalizePassInstructionArgs(_writer: Writer, _value: FinalizePassInstructionArgs): void {
}
export interface FinalizePassAccounts {
payer: PublicKey;
tradingAccount: PublicKey;
config: PublicKey;
payoutTally: PublicKey;
wallet: PublicKey;
sectorAuthority: PublicKey;
vaultProgram: PublicKey;
productRegistry: PublicKey;
vaultTraderState: PublicKey;
vaultState: PublicKey;
payoutClaim: PublicKey;
systemProgram: PublicKey;
eventAuthority: PublicKey;
program: PublicKey;
}
export function buildFinalizePassInstruction(config: DevelopmentConfig, accounts: FinalizePassAccounts, args: FinalizePassInstructionArgs, options: BindingOptions = {}): TransactionInstruction {
validateDevelopmentConfig(config);
validateOptions("lev", "finalize_pass", options);
if (!accounts.systemProgram.equals(new PublicKey("11111111111111111111111111111111"))) throw new DecodeError("InvalidAddress");
const writer = new Writer();
writer.fixed(Uint8Array.from([76, 227, 158, 191, 22, 76, 245, 13]), 8); writeFinalizePassInstructionArgs(writer, args);
const keys = [
accountMeta(accounts.payer, true, true),
accountMeta(accounts.tradingAccount, false, true),
accountMeta(accounts.config, false, true),
accountMeta(accounts.payoutTally, false, true),
accountMeta(accounts.wallet, false, true),
accountMeta(accounts.sectorAuthority, false, false),
accountMeta(accounts.vaultProgram, false, false),
accountMeta(accounts.productRegistry, false, true),
accountMeta(accounts.vaultTraderState, false, true),
accountMeta(accounts.vaultState, false, true),
accountMeta(accounts.payoutClaim, false, true),
accountMeta(accounts.systemProgram, false, false),
accountMeta(accounts.eventAuthority, false, false),
accountMeta(accounts.program, false, false),
]; keys.push(...(options.remainingAccounts ?? []));
return new TransactionInstruction({ programId: config.levProgramId, keys, data: Buffer.from(writer.finish()) }); }
export interface HoldAccountInstructionArgs {
evidenceHash: Uint8Array;
}
export function readHoldAccountInstructionArgs(reader: Reader): HoldAccountInstructionArgs { return {
evidenceHash: reader.take(32),
}; }
export function writeHoldAccountInstructionArgs(writer: Writer, value: HoldAccountInstructionArgs): void {
writer.fixed(value.evidenceHash, 32);
}
export interface HoldAccountAccounts {
evaluator: PublicKey;
tradingAccount: PublicKey;
wallet: PublicKey;
config: PublicKey;
eventAuthority: PublicKey;
program: PublicKey;
}
export function buildHoldAccountInstruction(config: DevelopmentConfig, accounts: HoldAccountAccounts, args: HoldAccountInstructionArgs, options: BindingOptions = {}): TransactionInstruction {
validateDevelopmentConfig(config);
validateOptions("lev", "hold_account", options);
const writer = new Writer();
writer.fixed(Uint8Array.from([107, 235, 144, 107, 148, 196, 229, 217]), 8); writeHoldAccountInstructionArgs(writer, args);
const keys = [
accountMeta(accounts.evaluator, true, false),
accountMeta(accounts.tradingAccount, false, true),
accountMeta(accounts.wallet, false, true),
accountMeta(accounts.config, false, false),
accountMeta(accounts.eventAuthority, false, false),
accountMeta(accounts.program, false, false),
]; keys.push(...(options.remainingAccounts ?? []));
return new TransactionInstruction({ programId: config.levProgramId, keys, data: Buffer.from(writer.finish()) }); }
export interface InitConfigInstructionArgs {
args: InitConfigArgs;
}
export function readInitConfigInstructionArgs(reader: Reader): InitConfigInstructionArgs { return {
args: readInitConfigArgs(reader),
}; }
export function writeInitConfigInstructionArgs(writer: Writer, value: InitConfigInstructionArgs): void {
writeInitConfigArgs(writer, value.args);
}
export interface InitConfigAccounts {
payer: PublicKey;
sl8Admin: PublicKey;
rovAdmin: PublicKey;
config: PublicKey;
payoutTally: PublicKey;
systemProgram: PublicKey;
}
export function buildInitConfigInstruction(config: DevelopmentConfig, accounts: InitConfigAccounts, args: InitConfigInstructionArgs, options: BindingOptions = {}): TransactionInstruction {
validateDevelopmentConfig(config);
validateOptions("lev", "init_config", options);
if (!accounts.rovAdmin.equals(new PublicKey("RovSQZxURnNgNkf7WkzRJTnhSBuN6tdfG2CQxp3rzKZ"))) throw new DecodeError("InvalidAddress");
if (!accounts.systemProgram.equals(new PublicKey("11111111111111111111111111111111"))) throw new DecodeError("InvalidAddress");
const writer = new Writer();
writer.fixed(Uint8Array.from([23, 235, 115, 232, 168, 96, 1, 231]), 8); writeInitConfigInstructionArgs(writer, args);
const keys = [
accountMeta(accounts.payer, true, true),
accountMeta(accounts.sl8Admin, true, false),
accountMeta(accounts.rovAdmin, true, false),
accountMeta(accounts.config, false, true),
accountMeta(accounts.payoutTally, false, true),
accountMeta(accounts.systemProgram, false, false),
]; keys.push(...(options.remainingAccounts ?? []));
return new TransactionInstruction({ programId: config.levProgramId, keys, data: Buffer.from(writer.finish()) }); }
export interface OpenAccountInstructionArgs {
tierIndex: number;
}
export function readOpenAccountInstructionArgs(reader: Reader): OpenAccountInstructionArgs { return {
tierIndex: reader.u8(),
}; }
export function writeOpenAccountInstructionArgs(writer: Writer, value: OpenAccountInstructionArgs): void {
writer.u8(value.tierIndex);
}
export interface OpenAccountAccounts {
trader: PublicKey;
payer: PublicKey;
config: PublicKey;
ruleset: PublicKey;
wallet: PublicKey;
tradingAccount: PublicKey;
sectorAuthority: PublicKey;
vaultProgram: PublicKey;
productRegistry: PublicKey;
vaultTraderState: PublicKey;
vaultState: PublicKey;
traderTokenAccount: PublicKey;
mint: PublicKey;
poolTokenAccount: PublicKey;
vaultSl8TokenAccount: PublicKey;
feeTokenAccount: PublicKey;
tokenProgram: PublicKey;
systemProgram: PublicKey;
eventAuthority: PublicKey;
program: PublicKey;
}
export function buildOpenAccountInstruction(config: DevelopmentConfig, accounts: OpenAccountAccounts, args: OpenAccountInstructionArgs, options: BindingOptions = {}): TransactionInstruction {
validateDevelopmentConfig(config);
validateOptions("lev", "open_account", options);
if (!accounts.tokenProgram.equals(new PublicKey("TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA"))) throw new DecodeError("InvalidAddress");
if (!accounts.systemProgram.equals(new PublicKey("11111111111111111111111111111111"))) throw new DecodeError("InvalidAddress");
const writer = new Writer();
writer.fixed(Uint8Array.from([101, 152, 91, 243, 176, 36, 189, 101]), 8); writeOpenAccountInstructionArgs(writer, args);
const keys = [
accountMeta(accounts.trader, true, true),
accountMeta(accounts.payer, true, true),
accountMeta(accounts.config, false, false),
accountMeta(accounts.ruleset, false, false),
accountMeta(accounts.wallet, false, true),
accountMeta(accounts.tradingAccount, false, true),
accountMeta(accounts.sectorAuthority, false, false),
accountMeta(accounts.vaultProgram, false, false),
accountMeta(accounts.productRegistry, false, true),
accountMeta(accounts.vaultTraderState, false, true),
accountMeta(accounts.vaultState, false, false),
accountMeta(accounts.traderTokenAccount, false, true),
accountMeta(accounts.mint, false, false),
accountMeta(accounts.poolTokenAccount, false, true),
accountMeta(accounts.vaultSl8TokenAccount, false, true),
accountMeta(accounts.feeTokenAccount, false, true),
accountMeta(accounts.tokenProgram, false, false),
accountMeta(accounts.systemProgram, false, false),
accountMeta(accounts.eventAuthority, false, false),
accountMeta(accounts.program, false, false),
]; keys.push(...(options.remainingAccounts ?? []));
return new TransactionInstruction({ programId: config.levProgramId, keys, data: Buffer.from(writer.finish()) }); }
export interface PostJournalInstructionArgs {
batchBytes: Uint8Array;
}
export function readPostJournalInstructionArgs(reader: Reader): PostJournalInstructionArgs { return {
batchBytes: readBoundedBytes(reader),
}; }
export function writePostJournalInstructionArgs(writer: Writer, value: PostJournalInstructionArgs): void {
writeBytes(writer, value.batchBytes);
}
export interface PostJournalAccounts {
evaluator: PublicKey;
tradingAccount: PublicKey;
config: PublicKey;
ruleset: PublicKey;
eventAuthority: PublicKey;
program: PublicKey;
}
export function buildPostJournalInstruction(config: DevelopmentConfig, accounts: PostJournalAccounts, args: PostJournalInstructionArgs, options: BindingOptions = {}): TransactionInstruction {
validateDevelopmentConfig(config);
validateOptions("lev", "post_journal", options);
const writer = new Writer();
writer.fixed(Uint8Array.from([214, 182, 154, 11, 239, 55, 174, 181]), 8); writePostJournalInstructionArgs(writer, args);
const keys = [
accountMeta(accounts.evaluator, true, true),
accountMeta(accounts.tradingAccount, false, true),
accountMeta(accounts.config, false, false),
accountMeta(accounts.ruleset, false, false),
accountMeta(accounts.eventAuthority, false, false),
accountMeta(accounts.program, false, false),
]; keys.push(...(options.remainingAccounts ?? []));
return new TransactionInstruction({ programId: config.levProgramId, keys, data: Buffer.from(writer.finish()) }); }
export interface RejectPassInstructionArgs {
reason: number;
}
export function readRejectPassInstructionArgs(reader: Reader): RejectPassInstructionArgs { return {
reason: reader.u8(),
}; }
export function writeRejectPassInstructionArgs(writer: Writer, value: RejectPassInstructionArgs): void {
writer.u8(value.reason);
}
export interface RejectPassAccounts {
evaluator: PublicKey;
tradingAccount: PublicKey;
config: PublicKey;
eventAuthority: PublicKey;
program: PublicKey;
}
export function buildRejectPassInstruction(config: DevelopmentConfig, accounts: RejectPassAccounts, args: RejectPassInstructionArgs, options: BindingOptions = {}): TransactionInstruction {
validateDevelopmentConfig(config);
validateOptions("lev", "reject_pass", options);
const writer = new Writer();
writer.fixed(Uint8Array.from([167, 170, 34, 88, 231, 141, 219, 228]), 8); writeRejectPassInstructionArgs(writer, args);
const keys = [
accountMeta(accounts.evaluator, true, false),
accountMeta(accounts.tradingAccount, false, true),
accountMeta(accounts.config, false, false),
accountMeta(accounts.eventAuthority, false, false),
accountMeta(accounts.program, false, false),
]; keys.push(...(options.remainingAccounts ?? []));
return new TransactionInstruction({ programId: config.levProgramId, keys, data: Buffer.from(writer.finish()) }); }
export interface ReleaseAccountInstructionArgs {
}
export function readReleaseAccountInstructionArgs(_reader: Reader): ReleaseAccountInstructionArgs { return {
}; }
export function writeReleaseAccountInstructionArgs(_writer: Writer, _value: ReleaseAccountInstructionArgs): void {
}
export interface ReleaseAccountAccounts {
trader: PublicKey;
tradingAccount: PublicKey;
wallet: PublicKey;
config: PublicKey;
sectorAuthority: PublicKey;
vaultProgram: PublicKey;
productRegistry: PublicKey;
vaultTraderState: PublicKey;
eventAuthority: PublicKey;
program: PublicKey;
}
export function buildReleaseAccountInstruction(config: DevelopmentConfig, accounts: ReleaseAccountAccounts, args: ReleaseAccountInstructionArgs, options: BindingOptions = {}): TransactionInstruction {
validateDevelopmentConfig(config);
validateOptions("lev", "release_account", options);
const writer = new Writer();
writer.fixed(Uint8Array.from([137, 165, 86, 11, 198, 211, 78, 15]), 8); writeReleaseAccountInstructionArgs(writer, args);
const keys = [
accountMeta(accounts.trader, true, false),
accountMeta(accounts.tradingAccount, false, true),
accountMeta(accounts.wallet, false, true),
accountMeta(accounts.config, false, false),
accountMeta(accounts.sectorAuthority, false, false),
accountMeta(accounts.vaultProgram, false, false),
accountMeta(accounts.productRegistry, false, false),
accountMeta(accounts.vaultTraderState, false, true),
accountMeta(accounts.eventAuthority, false, false),
accountMeta(accounts.program, false, false),
]; keys.push(...(options.remainingAccounts ?? []));
return new TransactionInstruction({ programId: config.levProgramId, keys, data: Buffer.from(writer.finish()) }); }
export interface ReleaseHoldInstructionArgs {
}
export function readReleaseHoldInstructionArgs(_reader: Reader): ReleaseHoldInstructionArgs { return {
}; }
export function writeReleaseHoldInstructionArgs(_writer: Writer, _value: ReleaseHoldInstructionArgs): void {
}
export interface ReleaseHoldAccounts {
config: PublicKey;
adminA: PublicKey;
adminB: PublicKey;
tradingAccount: PublicKey;
wallet: PublicKey;
eventAuthority: PublicKey;
program: PublicKey;
}
export function buildReleaseHoldInstruction(config: DevelopmentConfig, accounts: ReleaseHoldAccounts, args: ReleaseHoldInstructionArgs, options: BindingOptions = {}): TransactionInstruction {
validateDevelopmentConfig(config);
validateOptions("lev", "release_hold", options);
if ((options.adminApproval ?? "both") !== "both") throw new Error("Both admins required");
const writer = new Writer();
writer.fixed(Uint8Array.from([106, 109, 70, 162, 197, 158, 92, 243]), 8); writeReleaseHoldInstructionArgs(writer, args);
const keys = [
accountMeta(accounts.config, false, false),
accountMeta(accounts.adminA, options.adminApproval !== "adminB", false),
accountMeta(accounts.adminB, options.adminApproval !== "adminA", false),
accountMeta(accounts.tradingAccount, false, true),
accountMeta(accounts.wallet, false, true),
accountMeta(accounts.eventAuthority, false, false),
accountMeta(accounts.program, false, false),
]; keys.push(...(options.remainingAccounts ?? []));
return new TransactionInstruction({ programId: config.levProgramId, keys, data: Buffer.from(writer.finish()) }); }
export interface ReportFailInstructionArgs {
batchBytes: Uint8Array;
reason: number;
}
export function readReportFailInstructionArgs(reader: Reader): ReportFailInstructionArgs { return {
batchBytes: readBoundedBytes(reader),
reason: reader.u8(),
}; }
export function writeReportFailInstructionArgs(writer: Writer, value: ReportFailInstructionArgs): void {
writeBytes(writer, value.batchBytes);
writer.u8(value.reason);
}
export interface ReportFailAccounts {
evaluator: PublicKey;
tradingAccount: PublicKey;
config: PublicKey;
ruleset: PublicKey;
wallet: PublicKey;
sectorAuthority: PublicKey;
vaultProgram: PublicKey;
productRegistry: PublicKey;
vaultTraderState: PublicKey;
eventAuthority: PublicKey;
program: PublicKey;
}
export function buildReportFailInstruction(config: DevelopmentConfig, accounts: ReportFailAccounts, args: ReportFailInstructionArgs, options: BindingOptions = {}): TransactionInstruction {
validateDevelopmentConfig(config);
validateOptions("lev", "report_fail", options);
const writer = new Writer();
writer.fixed(Uint8Array.from([191, 77, 20, 219, 252, 197, 100, 149]), 8); writeReportFailInstructionArgs(writer, args);
const keys = [
accountMeta(accounts.evaluator, true, true),
accountMeta(accounts.tradingAccount, false, true),
accountMeta(accounts.config, false, false),
accountMeta(accounts.ruleset, false, false),
accountMeta(accounts.wallet, false, true),
accountMeta(accounts.sectorAuthority, false, false),
accountMeta(accounts.vaultProgram, false, false),
accountMeta(accounts.productRegistry, false, false),
accountMeta(accounts.vaultTraderState, false, true),
accountMeta(accounts.eventAuthority, false, false),
accountMeta(accounts.program, false, false),
]; keys.push(...(options.remainingAccounts ?? []));
return new TransactionInstruction({ programId: config.levProgramId, keys, data: Buffer.from(writer.finish()) }); }
export interface RequestAdvanceInstructionArgs {
}
export function readRequestAdvanceInstructionArgs(_reader: Reader): RequestAdvanceInstructionArgs { return {
}; }
export function writeRequestAdvanceInstructionArgs(_writer: Writer, _value: RequestAdvanceInstructionArgs): void {
}
export interface RequestAdvanceAccounts {
trader: PublicKey;
tradingAccount: PublicKey;
wallet: PublicKey;
config: PublicKey;
sectorAuthority: PublicKey;
vaultProgram: PublicKey;
productRegistry: PublicKey;
vaultTraderState: PublicKey;
eventAuthority: PublicKey;
program: PublicKey;
}
export function buildRequestAdvanceInstruction(config: DevelopmentConfig, accounts: RequestAdvanceAccounts, args: RequestAdvanceInstructionArgs, options: BindingOptions = {}): TransactionInstruction {
validateDevelopmentConfig(config);
validateOptions("lev", "request_advance", options);
const writer = new Writer();
writer.fixed(Uint8Array.from([30, 94, 222, 131, 223, 83, 0, 28]), 8); writeRequestAdvanceInstructionArgs(writer, args);
const keys = [
accountMeta(accounts.trader, true, false),
accountMeta(accounts.tradingAccount, false, true),
accountMeta(accounts.wallet, false, true),
accountMeta(accounts.config, false, false),
accountMeta(accounts.sectorAuthority, false, false),
accountMeta(accounts.vaultProgram, false, false),
accountMeta(accounts.productRegistry, false, false),
accountMeta(accounts.vaultTraderState, false, true),
accountMeta(accounts.eventAuthority, false, false),
accountMeta(accounts.program, false, false),
]; keys.push(...(options.remainingAccounts ?? []));
return new TransactionInstruction({ programId: config.levProgramId, keys, data: Buffer.from(writer.finish()) }); }
export interface ResetAccountInstructionArgs {
prevChallengeId: bigint;
}
export function readResetAccountInstructionArgs(reader: Reader): ResetAccountInstructionArgs { return {
prevChallengeId: reader.u64(),
}; }
export function writeResetAccountInstructionArgs(writer: Writer, value: ResetAccountInstructionArgs): void {
writer.u64(value.prevChallengeId);
}
export interface ResetAccountAccounts {
trader: PublicKey;
payer: PublicKey;
config: PublicKey;
ruleset: PublicKey;
wallet: PublicKey;
prevTradingAccount: PublicKey;
tradingAccount: PublicKey;
sectorAuthority: PublicKey;
vaultProgram: PublicKey;
productRegistry: PublicKey;
vaultTraderState: PublicKey;
prevVaultTraderState: PublicKey;
vaultState: PublicKey;
traderTokenAccount: PublicKey;
mint: PublicKey;
poolTokenAccount: PublicKey;
vaultSl8TokenAccount: PublicKey;
feeTokenAccount: PublicKey;
tokenProgram: PublicKey;
systemProgram: PublicKey;
eventAuthority: PublicKey;
program: PublicKey;
}
export function buildResetAccountInstruction(config: DevelopmentConfig, accounts: ResetAccountAccounts, args: ResetAccountInstructionArgs, options: BindingOptions = {}): TransactionInstruction {
validateDevelopmentConfig(config);
validateOptions("lev", "reset_account", options);
if (!accounts.tokenProgram.equals(new PublicKey("TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA"))) throw new DecodeError("InvalidAddress");
if (!accounts.systemProgram.equals(new PublicKey("11111111111111111111111111111111"))) throw new DecodeError("InvalidAddress");
const writer = new Writer();
writer.fixed(Uint8Array.from([17, 72, 171, 223, 38, 215, 14, 110]), 8); writeResetAccountInstructionArgs(writer, args);
const keys = [
accountMeta(accounts.trader, true, true),
accountMeta(accounts.payer, true, true),
accountMeta(accounts.config, false, false),
accountMeta(accounts.ruleset, false, false),
accountMeta(accounts.wallet, false, true),
accountMeta(accounts.prevTradingAccount, false, true),
accountMeta(accounts.tradingAccount, false, true),
accountMeta(accounts.sectorAuthority, false, false),
accountMeta(accounts.vaultProgram, false, false),
accountMeta(accounts.productRegistry, false, true),
accountMeta(accounts.vaultTraderState, false, true),
accountMeta(accounts.prevVaultTraderState, false, true),
accountMeta(accounts.vaultState, false, false),
accountMeta(accounts.traderTokenAccount, false, true),
accountMeta(accounts.mint, false, false),
accountMeta(accounts.poolTokenAccount, false, true),
accountMeta(accounts.vaultSl8TokenAccount, false, true),
accountMeta(accounts.feeTokenAccount, false, true),
accountMeta(accounts.tokenProgram, false, false),
accountMeta(accounts.systemProgram, false, false),
accountMeta(accounts.eventAuthority, false, false),
accountMeta(accounts.program, false, false),
]; keys.push(...(options.remainingAccounts ?? []));
return new TransactionInstruction({ programId: config.levProgramId, keys, data: Buffer.from(writer.finish()) }); }
export interface SetEvaluatorInstructionArgs {
newKey: PublicKey;
}
export function readSetEvaluatorInstructionArgs(reader: Reader): SetEvaluatorInstructionArgs { return {
newKey: reader.pubkey(),
}; }
export function writeSetEvaluatorInstructionArgs(writer: Writer, value: SetEvaluatorInstructionArgs): void {
writePublicKey(writer, value.newKey);
}
export interface SetEvaluatorAccounts {
config: PublicKey;
adminA: PublicKey;
adminB: PublicKey;
eventAuthority: PublicKey;
program: PublicKey;
}
export function buildSetEvaluatorInstruction(config: DevelopmentConfig, accounts: SetEvaluatorAccounts, args: SetEvaluatorInstructionArgs, options: BindingOptions = {}): TransactionInstruction {
validateDevelopmentConfig(config);
validateOptions("lev", "set_evaluator", options);
if ((options.adminApproval ?? "both") !== "both") throw new Error("Both admins required");
const writer = new Writer();
writer.fixed(Uint8Array.from([233, 46, 18, 129, 80, 34, 48, 235]), 8); writeSetEvaluatorInstructionArgs(writer, args);
const keys = [
accountMeta(accounts.config, false, true),
accountMeta(accounts.adminA, options.adminApproval !== "adminB", false),
accountMeta(accounts.adminB, options.adminApproval !== "adminA", false),
accountMeta(accounts.eventAuthority, false, false),
accountMeta(accounts.program, false, false),
]; keys.push(...(options.remainingAccounts ?? []));
return new TransactionInstruction({ programId: config.levProgramId, keys, data: Buffer.from(writer.finish()) }); }
export interface SetLimitsInstructionArgs {
passDelaySecs: number;
maxPayoutPerWindow: bigint;
windowSecs: number;
}
export function readSetLimitsInstructionArgs(reader: Reader): SetLimitsInstructionArgs { return {
passDelaySecs: reader.u32(),
maxPayoutPerWindow: reader.u64(),
windowSecs: reader.u32(),
}; }
export function writeSetLimitsInstructionArgs(writer: Writer, value: SetLimitsInstructionArgs): void {
writer.u32(value.passDelaySecs);
writer.u64(value.maxPayoutPerWindow);
writer.u32(value.windowSecs);
}
export interface SetLimitsAccounts {
config: PublicKey;
adminA: PublicKey;
adminB: PublicKey;
eventAuthority: PublicKey;
program: PublicKey;
}
export function buildSetLimitsInstruction(config: DevelopmentConfig, accounts: SetLimitsAccounts, args: SetLimitsInstructionArgs, options: BindingOptions = {}): TransactionInstruction {
validateDevelopmentConfig(config);
validateOptions("lev", "set_limits", options);
if ((options.adminApproval ?? "both") !== "both") throw new Error("Both admins required");
const writer = new Writer();
writer.fixed(Uint8Array.from([207, 50, 250, 67, 211, 33, 70, 91]), 8); writeSetLimitsInstructionArgs(writer, args);
const keys = [
accountMeta(accounts.config, false, true),
accountMeta(accounts.adminA, options.adminApproval !== "adminB", false),
accountMeta(accounts.adminB, options.adminApproval !== "adminA", false),
accountMeta(accounts.eventAuthority, false, false),
accountMeta(accounts.program, false, false),
]; keys.push(...(options.remainingAccounts ?? []));
return new TransactionInstruction({ programId: config.levProgramId, keys, data: Buffer.from(writer.finish()) }); }
export interface SetPausedInstructionArgs {
paused: boolean;
}
export function readSetPausedInstructionArgs(reader: Reader): SetPausedInstructionArgs { return {
paused: reader.bool(),
}; }
export function writeSetPausedInstructionArgs(writer: Writer, value: SetPausedInstructionArgs): void {
writer.bool(value.paused);
}
export interface SetPausedAccounts {
config: PublicKey;
adminA: PublicKey;
adminB: PublicKey;
eventAuthority: PublicKey;
program: PublicKey;
}
export function buildSetPausedInstruction(config: DevelopmentConfig, accounts: SetPausedAccounts, args: SetPausedInstructionArgs, options: BindingOptions = {}): TransactionInstruction {
validateDevelopmentConfig(config);
validateOptions("lev", "set_paused", options);
if (!args.paused && (options.adminApproval ?? "both") !== "both") throw new Error("Both admins required");
const writer = new Writer();
writer.fixed(Uint8Array.from([91, 60, 125, 192, 176, 225, 166, 218]), 8); writeSetPausedInstructionArgs(writer, args);
const keys = [
accountMeta(accounts.config, false, true),
accountMeta(accounts.adminA, options.adminApproval !== "adminB", false),
accountMeta(accounts.adminB, options.adminApproval !== "adminA", false),
accountMeta(accounts.eventAuthority, false, false),
accountMeta(accounts.program, false, false),
]; keys.push(...(options.remainingAccounts ?? []));
return new TransactionInstruction({ programId: config.levProgramId, keys, data: Buffer.from(writer.finish()) }); }
export interface TouchActivityInstructionArgs {
}
export function readTouchActivityInstructionArgs(_reader: Reader): TouchActivityInstructionArgs { return {
}; }
export function writeTouchActivityInstructionArgs(_writer: Writer, _value: TouchActivityInstructionArgs): void {
}
export interface TouchActivityAccounts {
evaluator: PublicKey;
tradingAccount: PublicKey;
wallet: PublicKey;
config: PublicKey;
sectorAuthority: PublicKey;
vaultProgram: PublicKey;
productRegistry: PublicKey;
vaultTraderState: PublicKey;
eventAuthority: PublicKey;
program: PublicKey;
}
export function buildTouchActivityInstruction(config: DevelopmentConfig, accounts: TouchActivityAccounts, args: TouchActivityInstructionArgs, options: BindingOptions = {}): TransactionInstruction {
validateDevelopmentConfig(config);
validateOptions("lev", "touch_activity", options);
const writer = new Writer();
writer.fixed(Uint8Array.from([51, 242, 242, 164, 4, 213, 246, 52]), 8); writeTouchActivityInstructionArgs(writer, args);
const keys = [
accountMeta(accounts.evaluator, true, false),
accountMeta(accounts.tradingAccount, false, true),
accountMeta(accounts.wallet, false, true),
accountMeta(accounts.config, false, false),
accountMeta(accounts.sectorAuthority, false, false),
accountMeta(accounts.vaultProgram, false, false),
accountMeta(accounts.productRegistry, false, false),
accountMeta(accounts.vaultTraderState, false, true),
accountMeta(accounts.eventAuthority, false, false),
accountMeta(accounts.program, false, false),
]; keys.push(...(options.remainingAccounts ?? []));
return new TransactionInstruction({ programId: config.levProgramId, keys, data: Buffer.from(writer.finish()) }); }
export interface UnbanWalletInstructionArgs {
trader: PublicKey;
}
export function readUnbanWalletInstructionArgs(reader: Reader): UnbanWalletInstructionArgs { return {
trader: reader.pubkey(),
}; }
export function writeUnbanWalletInstructionArgs(writer: Writer, value: UnbanWalletInstructionArgs): void {
writePublicKey(writer, value.trader);
}
export interface UnbanWalletAccounts {
config: PublicKey;
adminA: PublicKey;
adminB: PublicKey;
wallet: PublicKey;
eventAuthority: PublicKey;
program: PublicKey;
}
export function buildUnbanWalletInstruction(config: DevelopmentConfig, accounts: UnbanWalletAccounts, args: UnbanWalletInstructionArgs, options: BindingOptions = {}): TransactionInstruction {
validateDevelopmentConfig(config);
validateOptions("lev", "unban_wallet", options);
if ((options.adminApproval ?? "both") !== "both") throw new Error("Both admins required");
const writer = new Writer();
writer.fixed(Uint8Array.from([228, 241, 146, 40, 80, 77, 117, 20]), 8); writeUnbanWalletInstructionArgs(writer, args);
const keys = [
accountMeta(accounts.config, false, false),
accountMeta(accounts.adminA, options.adminApproval !== "adminB", false),
accountMeta(accounts.adminB, options.adminApproval !== "adminA", false),
accountMeta(accounts.wallet, false, true),
accountMeta(accounts.eventAuthority, false, false),
accountMeta(accounts.program, false, false),
]; keys.push(...(options.remainingAccounts ?? []));
return new TransactionInstruction({ programId: config.levProgramId, keys, data: Buffer.from(writer.finish()) }); }
export interface UpdateMarketInstructionArgs {
args: UpdateMarketArgs;
}
export function readUpdateMarketInstructionArgs(reader: Reader): UpdateMarketInstructionArgs { return {
args: readUpdateMarketArgs(reader),
}; }
export function writeUpdateMarketInstructionArgs(writer: Writer, value: UpdateMarketInstructionArgs): void {
writeUpdateMarketArgs(writer, value.args);
}
export interface UpdateMarketAccounts {
config: PublicKey;
adminA: PublicKey;
adminB: PublicKey;
market: PublicKey;
eventAuthority: PublicKey;
program: PublicKey;
}
export function buildUpdateMarketInstruction(config: DevelopmentConfig, accounts: UpdateMarketAccounts, args: UpdateMarketInstructionArgs, options: BindingOptions = {}): TransactionInstruction {
validateDevelopmentConfig(config);
validateOptions("lev", "update_market", options);
const writer = new Writer();
writer.fixed(Uint8Array.from([153, 39, 2, 197, 179, 50, 199, 217]), 8); writeUpdateMarketInstructionArgs(writer, args);
const keys = [
accountMeta(accounts.config, false, false),
accountMeta(accounts.adminA, options.adminApproval !== "adminB", false),
accountMeta(accounts.adminB, options.adminApproval !== "adminA", false),
accountMeta(accounts.market, false, true),
accountMeta(accounts.eventAuthority, false, false),
accountMeta(accounts.program, false, false),
]; keys.push(...(options.remainingAccounts ?? []));
return new TransactionInstruction({ programId: config.levProgramId, keys, data: Buffer.from(writer.finish()) }); }
export interface VetoPassInstructionArgs {
}
export function readVetoPassInstructionArgs(_reader: Reader): VetoPassInstructionArgs { return {
}; }
export function writeVetoPassInstructionArgs(_writer: Writer, _value: VetoPassInstructionArgs): void {
}
export interface VetoPassAccounts {
config: PublicKey;
adminA: PublicKey;
adminB: PublicKey;
tradingAccount: PublicKey;
eventAuthority: PublicKey;
program: PublicKey;
}
export function buildVetoPassInstruction(config: DevelopmentConfig, accounts: VetoPassAccounts, args: VetoPassInstructionArgs, options: BindingOptions = {}): TransactionInstruction {
validateDevelopmentConfig(config);
validateOptions("lev", "veto_pass", options);
if ((options.adminApproval ?? "both") !== "both") throw new Error("Both admins required");
const writer = new Writer();
writer.fixed(Uint8Array.from([162, 201, 235, 138, 77, 64, 24, 70]), 8); writeVetoPassInstructionArgs(writer, args);
const keys = [
accountMeta(accounts.config, false, false),
accountMeta(accounts.adminA, options.adminApproval !== "adminB", false),
accountMeta(accounts.adminB, options.adminApproval !== "adminA", false),
accountMeta(accounts.tradingAccount, false, true),
accountMeta(accounts.eventAuthority, false, false),
accountMeta(accounts.program, false, false),
]; keys.push(...(options.remainingAccounts ?? []));
return new TransactionInstruction({ programId: config.levProgramId, keys, data: Buffer.from(writer.finish()) }); }
export type DecodedInstruction = { kind: "ban_wallet"; args: BanWalletInstructionArgs } | { kind: "cancel_pass"; args: CancelPassInstructionArgs } | { kind: "close_account"; args: CloseAccountInstructionArgs } | { kind: "confirm_pass"; args: ConfirmPassInstructionArgs } | { kind: "create_market"; args: CreateMarketInstructionArgs } | { kind: "create_ruleset"; args: CreateRulesetInstructionArgs } | { kind: "fail_for_violation"; args: FailForViolationInstructionArgs } | { kind: "finalize_pass"; args: FinalizePassInstructionArgs } | { kind: "hold_account"; args: HoldAccountInstructionArgs } | { kind: "init_config"; args: InitConfigInstructionArgs } | { kind: "open_account"; args: OpenAccountInstructionArgs } | { kind: "post_journal"; args: PostJournalInstructionArgs } | { kind: "reject_pass"; args: RejectPassInstructionArgs } | { kind: "release_account"; args: ReleaseAccountInstructionArgs } | { kind: "release_hold"; args: ReleaseHoldInstructionArgs } | { kind: "report_fail"; args: ReportFailInstructionArgs } | { kind: "request_advance"; args: RequestAdvanceInstructionArgs } | { kind: "reset_account"; args: ResetAccountInstructionArgs } | { kind: "set_evaluator"; args: SetEvaluatorInstructionArgs } | { kind: "set_limits"; args: SetLimitsInstructionArgs } | { kind: "set_paused"; args: SetPausedInstructionArgs } | { kind: "touch_activity"; args: TouchActivityInstructionArgs } | { kind: "unban_wallet"; args: UnbanWalletInstructionArgs } | { kind: "update_market"; args: UpdateMarketInstructionArgs } | { kind: "veto_pass"; args: VetoPassInstructionArgs };
export function decodeInstruction(config: DevelopmentConfig, program: PublicKey, data: Uint8Array): DecodedInstruction {
validateDevelopmentConfig(config);
if (!program.equals(config.levProgramId)) throw new DecodeError("WrongOwner");
const reader = new Reader(data); const discriminator = reader.take(8); let value: DecodedInstruction;
if ([149, 17, 211, 245, 234, 34, 216, 70].every((byte, index) => discriminator[index] === byte)) value = { kind: "ban_wallet", args: readBanWalletInstructionArgs(reader) };
else if ([136, 162, 112, 3, 11, 224, 120, 151].every((byte, index) => discriminator[index] === byte)) value = { kind: "cancel_pass", args: readCancelPassInstructionArgs(reader) };
else if ([125, 255, 149, 14, 110, 34, 72, 24].every((byte, index) => discriminator[index] === byte)) value = { kind: "close_account", args: readCloseAccountInstructionArgs(reader) };
else if ([164, 43, 219, 233, 11, 117, 244, 186].every((byte, index) => discriminator[index] === byte)) value = { kind: "confirm_pass", args: readConfirmPassInstructionArgs(reader) };
else if ([103, 226, 97, 235, 200, 188, 251, 254].every((byte, index) => discriminator[index] === byte)) value = { kind: "create_market", args: readCreateMarketInstructionArgs(reader) };
else if ([123, 244, 242, 133, 232, 203, 73, 198].every((byte, index) => discriminator[index] === byte)) value = { kind: "create_ruleset", args: readCreateRulesetInstructionArgs(reader) };
else if ([215, 146, 77, 206, 222, 132, 247, 211].every((byte, index) => discriminator[index] === byte)) value = { kind: "fail_for_violation", args: readFailForViolationInstructionArgs(reader) };
else if ([76, 227, 158, 191, 22, 76, 245, 13].every((byte, index) => discriminator[index] === byte)) value = { kind: "finalize_pass", args: readFinalizePassInstructionArgs(reader) };
else if ([107, 235, 144, 107, 148, 196, 229, 217].every((byte, index) => discriminator[index] === byte)) value = { kind: "hold_account", args: readHoldAccountInstructionArgs(reader) };
else if ([23, 235, 115, 232, 168, 96, 1, 231].every((byte, index) => discriminator[index] === byte)) value = { kind: "init_config", args: readInitConfigInstructionArgs(reader) };
else if ([101, 152, 91, 243, 176, 36, 189, 101].every((byte, index) => discriminator[index] === byte)) value = { kind: "open_account", args: readOpenAccountInstructionArgs(reader) };
else if ([214, 182, 154, 11, 239, 55, 174, 181].every((byte, index) => discriminator[index] === byte)) value = { kind: "post_journal", args: readPostJournalInstructionArgs(reader) };
else if ([167, 170, 34, 88, 231, 141, 219, 228].every((byte, index) => discriminator[index] === byte)) value = { kind: "reject_pass", args: readRejectPassInstructionArgs(reader) };
else if ([137, 165, 86, 11, 198, 211, 78, 15].every((byte, index) => discriminator[index] === byte)) value = { kind: "release_account", args: readReleaseAccountInstructionArgs(reader) };
else if ([106, 109, 70, 162, 197, 158, 92, 243].every((byte, index) => discriminator[index] === byte)) value = { kind: "release_hold", args: readReleaseHoldInstructionArgs(reader) };
else if ([191, 77, 20, 219, 252, 197, 100, 149].every((byte, index) => discriminator[index] === byte)) value = { kind: "report_fail", args: readReportFailInstructionArgs(reader) };
else if ([30, 94, 222, 131, 223, 83, 0, 28].every((byte, index) => discriminator[index] === byte)) value = { kind: "request_advance", args: readRequestAdvanceInstructionArgs(reader) };
else if ([17, 72, 171, 223, 38, 215, 14, 110].every((byte, index) => discriminator[index] === byte)) value = { kind: "reset_account", args: readResetAccountInstructionArgs(reader) };
else if ([233, 46, 18, 129, 80, 34, 48, 235].every((byte, index) => discriminator[index] === byte)) value = { kind: "set_evaluator", args: readSetEvaluatorInstructionArgs(reader) };
else if ([207, 50, 250, 67, 211, 33, 70, 91].every((byte, index) => discriminator[index] === byte)) value = { kind: "set_limits", args: readSetLimitsInstructionArgs(reader) };
else if ([91, 60, 125, 192, 176, 225, 166, 218].every((byte, index) => discriminator[index] === byte)) value = { kind: "set_paused", args: readSetPausedInstructionArgs(reader) };
else if ([51, 242, 242, 164, 4, 213, 246, 52].every((byte, index) => discriminator[index] === byte)) value = { kind: "touch_activity", args: readTouchActivityInstructionArgs(reader) };
else if ([228, 241, 146, 40, 80, 77, 117, 20].every((byte, index) => discriminator[index] === byte)) value = { kind: "unban_wallet", args: readUnbanWalletInstructionArgs(reader) };
else if ([153, 39, 2, 197, 179, 50, 199, 217].every((byte, index) => discriminator[index] === byte)) value = { kind: "update_market", args: readUpdateMarketInstructionArgs(reader) };
else if ([162, 201, 235, 138, 77, 64, 24, 70].every((byte, index) => discriminator[index] === byte)) value = { kind: "veto_pass", args: readVetoPassInstructionArgs(reader) };
else throw new DecodeError("InvalidDiscriminator"); reader.finish(); return value; }
