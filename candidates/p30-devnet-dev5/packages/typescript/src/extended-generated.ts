import { PublicKey } from "@solana/web3.js";
import { Reader, DecodeError } from "./wire.js";
import { type DevelopmentConfig, validateDevelopmentConfig } from "./config.js";
import { protocol } from "./generated.js";
export interface Session {
  startMin: number;
  endMin: number;
}
export function readSession(reader: Reader): Session { return {
  startMin: reader.u16(),
  endMin: reader.u16(),
}; }
export interface SectorConfig {
  adminA: PublicKey;
  adminB: PublicKey;
  evaluator: PublicKey;
  vaultProgram: PublicKey;
  sl8Wallet: PublicKey;
  currentRuleset: number;
  marketCount: number;
  paused: number;
  bump: number;
  passDelaySecs: number;
  maxPayoutPerWindow: bigint;
  windowSecs: number;
  windowStart: bigint;
  windowTotal: bigint;
  reserved: Uint8Array;
}
export function readSectorConfig(reader: Reader): SectorConfig { return {
  adminA: reader.pubkey(),
  adminB: reader.pubkey(),
  evaluator: reader.pubkey(),
  vaultProgram: reader.pubkey(),
  sl8Wallet: reader.pubkey(),
  currentRuleset: reader.u16(),
  marketCount: reader.u16(),
  paused: reader.u8(),
  bump: reader.u8(),
  passDelaySecs: reader.u32(),
  maxPayoutPerWindow: reader.u64(),
  windowSecs: reader.u32(),
  windowStart: reader.i64(),
  windowTotal: reader.u64(),
  reserved: reader.take(64),
}; }
export interface RuleSet {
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
  bump: number;
  reserved: Uint8Array;
}
export function readRuleSet(reader: Reader): RuleSet { return {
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
  bump: reader.u8(),
  reserved: reader.take(31),
}; }
export interface Market {
  marketId: number;
  class: number;
  status: number;
  feedId: Uint8Array;
  maxAgeSecs: number;
  qtyStep: bigint;
  qtyMin: bigint;
  maxNotionalUsd: bigint;
  sessionCount: number;
  sessions: Session[];
  quoteConvMarket: number;
  bump: number;
  reserved: Uint8Array;
}
export function readMarket(reader: Reader): Market { return {
  marketId: reader.u16(),
  class: reader.u8(),
  status: reader.u8(),
  feedId: reader.take(32),
  maxAgeSecs: reader.u16(),
  qtyStep: reader.u64(),
  qtyMin: reader.u64(),
  maxNotionalUsd: reader.u64(),
  sessionCount: reader.u8(),
  sessions: Array.from({ length: 6 }, () => readSession(reader)),
  quoteConvMarket: reader.u16(),
  bump: reader.u8(),
  reserved: reader.take(30),
}; }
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
export interface AccountAbandoned {
  account: PublicKey;
  trader: PublicKey;
  time: bigint;
}
export function readAccountAbandoned(reader: Reader): AccountAbandoned { return {
  account: reader.pubkey(),
  trader: reader.pubkey(),
  time: reader.i64(),
}; }
export interface AccountFailed {
  account: PublicKey;
  reason: number;
  b: bigint;
  seq: bigint;
  journalHash: Uint8Array;
}
export function readAccountFailed(reader: Reader): AccountFailed { return {
  account: reader.pubkey(),
  reason: reader.u8(),
  b: reader.i64(),
  seq: reader.u64(),
  journalHash: reader.take(32),
}; }
export interface AccountHeld {
  account: PublicKey;
  trader: PublicKey;
  evidenceHash: Uint8Array;
}
export function readAccountHeld(reader: Reader): AccountHeld { return {
  account: reader.pubkey(),
  trader: reader.pubkey(),
  evidenceHash: reader.take(32),
}; }
export interface AccountReset {
  prevAccount: PublicKey;
  account: PublicKey;
  trader: PublicKey;
  prevChallengeId: bigint;
  challengeId: bigint;
  phase: number;
  price: bigint;
  fee: bigint;
  payoutCount: bigint;
  time: bigint;
}
export function readAccountReset(reader: Reader): AccountReset { return {
  prevAccount: reader.pubkey(),
  account: reader.pubkey(),
  trader: reader.pubkey(),
  prevChallengeId: reader.u64(),
  challengeId: reader.u64(),
  phase: reader.u8(),
  price: reader.u64(),
  fee: reader.u64(),
  payoutCount: reader.u64(),
  time: reader.i64(),
}; }
export interface EvaluatorChanged {
  old: PublicKey;
  new: PublicKey;
}
export function readEvaluatorChanged(reader: Reader): EvaluatorChanged { return {
  old: reader.pubkey(),
  new: reader.pubkey(),
}; }
export interface EventLog {
  account: PublicKey;
  seq: bigint;
  eventBytes: Uint8Array;
  proofBytes: Uint8Array;
}
export function readEventLog(reader: Reader): EventLog { return {
  account: reader.pubkey(),
  seq: reader.u64(),
  eventBytes: reader.bytes(),
  proofBytes: reader.bytes(),
}; }
export interface HoldReleased {
  account: PublicKey;
  trader: PublicKey;
}
export function readHoldReleased(reader: Reader): HoldReleased { return {
  account: reader.pubkey(),
  trader: reader.pubkey(),
}; }
export interface LimitsChanged {
  oldPassDelaySecs: number;
  oldMaxPayoutPerWindow: bigint;
  oldWindowSecs: number;
  newPassDelaySecs: number;
  newMaxPayoutPerWindow: bigint;
  newWindowSecs: number;
}
export function readLimitsChanged(reader: Reader): LimitsChanged { return {
  oldPassDelaySecs: reader.u32(),
  oldMaxPayoutPerWindow: reader.u64(),
  oldWindowSecs: reader.u32(),
  newPassDelaySecs: reader.u32(),
  newMaxPayoutPerWindow: reader.u64(),
  newWindowSecs: reader.u32(),
}; }
export interface MarketCreated {
  marketId: number;
  class: number;
  feedId: Uint8Array;
}
export function readMarketCreated(reader: Reader): MarketCreated { return {
  marketId: reader.u16(),
  class: reader.u8(),
  feedId: reader.take(32),
}; }
export interface MarketFeedChanged {
  marketId: number;
  oldFeed: Uint8Array;
  newFeed: Uint8Array;
  slot: bigint;
}
export function readMarketFeedChanged(reader: Reader): MarketFeedChanged { return {
  marketId: reader.u16(),
  oldFeed: reader.take(32),
  newFeed: reader.take(32),
  slot: reader.u64(),
}; }
export interface MarketUpdated {
  marketId: number;
}
export function readMarketUpdated(reader: Reader): MarketUpdated { return {
  marketId: reader.u16(),
}; }
export interface Opened {
  account: PublicKey;
  trader: PublicKey;
  challengeId: bigint;
  sizeS: bigint;
  tierIndex: number;
  phase: number;
  rulesetVersion: number;
  genesisHash: Uint8Array;
  time: bigint;
}
export function readOpened(reader: Reader): Opened { return {
  account: reader.pubkey(),
  trader: reader.pubkey(),
  challengeId: reader.u64(),
  sizeS: reader.u64(),
  tierIndex: reader.u8(),
  phase: reader.u8(),
  rulesetVersion: reader.u16(),
  genesisHash: reader.take(32),
  time: reader.i64(),
}; }
export interface PassCancelled {
  account: PublicKey;
  phase: number;
  time: bigint;
}
export function readPassCancelled(reader: Reader): PassCancelled { return {
  account: reader.pubkey(),
  phase: reader.u8(),
  time: reader.i64(),
}; }
export interface PassConfirmed {
  account: PublicKey;
  phase: number;
  amount: bigint;
  b: bigint;
  seq: bigint;
  journalHash: Uint8Array;
  eligibleAt: bigint;
}
export function readPassConfirmed(reader: Reader): PassConfirmed { return {
  account: reader.pubkey(),
  phase: reader.u8(),
  amount: reader.u64(),
  b: reader.i64(),
  seq: reader.u64(),
  journalHash: reader.take(32),
  eligibleAt: reader.i64(),
}; }
export interface PassFinalized {
  account: PublicKey;
  phase: number;
  toPhase: number;
  amount: bigint;
  requestId: bigint;
  tallyCount: bigint;
  tallyTotal: bigint;
  windowTotal: bigint;
  time: bigint;
}
export function readPassFinalized(reader: Reader): PassFinalized { return {
  account: reader.pubkey(),
  phase: reader.u8(),
  toPhase: reader.u8(),
  amount: reader.u64(),
  requestId: reader.u64(),
  tallyCount: reader.u64(),
  tallyTotal: reader.u64(),
  windowTotal: reader.u64(),
  time: reader.i64(),
}; }
export interface PassRejected {
  account: PublicKey;
  phase: number;
  reason: number;
}
export function readPassRejected(reader: Reader): PassRejected { return {
  account: reader.pubkey(),
  phase: reader.u8(),
  reason: reader.u8(),
}; }
export interface PassRequested {
  account: PublicKey;
  phase: number;
  amount: bigint;
  b: bigint;
  seq: bigint;
  journalHash: Uint8Array;
  time: bigint;
}
export function readPassRequested(reader: Reader): PassRequested { return {
  account: reader.pubkey(),
  phase: reader.u8(),
  amount: reader.u64(),
  b: reader.i64(),
  seq: reader.u64(),
  journalHash: reader.take(32),
  time: reader.i64(),
}; }
export interface PassVetoed {
  account: PublicKey;
  phase: number;
  adminA: PublicKey;
  adminB: PublicKey;
  slot: bigint;
}
export function readPassVetoed(reader: Reader): PassVetoed { return {
  account: reader.pubkey(),
  phase: reader.u8(),
  adminA: reader.pubkey(),
  adminB: reader.pubkey(),
  slot: reader.u64(),
}; }
export interface PausedChanged {
  paused: boolean;
}
export function readPausedChanged(reader: Reader): PausedChanged { return {
  paused: reader.bool(),
}; }
export interface PhaseAdvanced {
  account: PublicKey;
  fromPhase: number;
  toPhase: number;
  time: bigint;
}
export function readPhaseAdvanced(reader: Reader): PhaseAdvanced { return {
  account: reader.pubkey(),
  fromPhase: reader.u8(),
  toPhase: reader.u8(),
  time: reader.i64(),
}; }
export interface RuleSetCreated {
  version: number;
}
export function readRuleSetCreated(reader: Reader): RuleSetCreated { return {
  version: reader.u16(),
}; }
export interface ViolationFail {
  account: PublicKey;
  trader: PublicKey;
  evidenceHash: Uint8Array;
}
export function readViolationFail(reader: Reader): ViolationFail { return {
  account: reader.pubkey(),
  trader: reader.pubkey(),
  evidenceHash: reader.take(32),
}; }
export interface WalletBanned {
  trader: PublicKey;
  evidenceHash: Uint8Array;
}
export function readWalletBanned(reader: Reader): WalletBanned { return {
  trader: reader.pubkey(),
  evidenceHash: reader.take(32),
}; }
export interface WalletUnbanned {
  trader: PublicKey;
}
export function readWalletUnbanned(reader: Reader): WalletUnbanned { return {
  trader: reader.pubkey(),
}; }
export type LevEvent = { kind: "AccountAbandoned"; value: AccountAbandoned } | { kind: "AccountFailed"; value: AccountFailed } | { kind: "AccountHeld"; value: AccountHeld } | { kind: "AccountReset"; value: AccountReset } | { kind: "EvaluatorChanged"; value: EvaluatorChanged } | { kind: "EventLog"; value: EventLog } | { kind: "HoldReleased"; value: HoldReleased } | { kind: "LimitsChanged"; value: LimitsChanged } | { kind: "MarketCreated"; value: MarketCreated } | { kind: "MarketFeedChanged"; value: MarketFeedChanged } | { kind: "MarketUpdated"; value: MarketUpdated } | { kind: "Opened"; value: Opened } | { kind: "PassCancelled"; value: PassCancelled } | { kind: "PassConfirmed"; value: PassConfirmed } | { kind: "PassFinalized"; value: PassFinalized } | { kind: "PassRejected"; value: PassRejected } | { kind: "PassRequested"; value: PassRequested } | { kind: "PassVetoed"; value: PassVetoed } | { kind: "PausedChanged"; value: PausedChanged } | { kind: "PhaseAdvanced"; value: PhaseAdvanced } | { kind: "RuleSetCreated"; value: RuleSetCreated } | { kind: "ViolationFail"; value: ViolationFail } | { kind: "WalletBanned"; value: WalletBanned } | { kind: "WalletUnbanned"; value: WalletUnbanned };
export function decodeLevEventCpi(config: DevelopmentConfig, program: PublicKey, data: Uint8Array): LevEvent {
validateDevelopmentConfig(config);
if (!program.equals(config.levProgramId)) throw new DecodeError("WrongOwner");
const reader = new Reader(data);
if (!reader.matches(protocol.eventCpiTag)) throw new DecodeError("InvalidDiscriminator");
const discriminator = reader.take(8);
let event: LevEvent;
if ([214, 162, 207, 60, 170, 185, 219, 141].every((byte, index) => discriminator[index] === byte)) event = { kind: "AccountAbandoned", value: readAccountAbandoned(reader) };
else if ([132, 17, 214, 94, 52, 93, 161, 54].every((byte, index) => discriminator[index] === byte)) event = { kind: "AccountFailed", value: readAccountFailed(reader) };
else if ([96, 72, 221, 42, 10, 57, 218, 152].every((byte, index) => discriminator[index] === byte)) event = { kind: "AccountHeld", value: readAccountHeld(reader) };
else if ([124, 143, 144, 228, 12, 116, 90, 28].every((byte, index) => discriminator[index] === byte)) event = { kind: "AccountReset", value: readAccountReset(reader) };
else if ([12, 12, 243, 154, 228, 113, 169, 32].every((byte, index) => discriminator[index] === byte)) event = { kind: "EvaluatorChanged", value: readEvaluatorChanged(reader) };
else if ([231, 114, 158, 102, 113, 250, 51, 152].every((byte, index) => discriminator[index] === byte)) event = { kind: "EventLog", value: readEventLog(reader) };
else if ([168, 49, 116, 33, 191, 86, 197, 90].every((byte, index) => discriminator[index] === byte)) event = { kind: "HoldReleased", value: readHoldReleased(reader) };
else if ([124, 11, 98, 161, 150, 103, 33, 110].every((byte, index) => discriminator[index] === byte)) event = { kind: "LimitsChanged", value: readLimitsChanged(reader) };
else if ([88, 184, 130, 231, 226, 84, 6, 58].every((byte, index) => discriminator[index] === byte)) event = { kind: "MarketCreated", value: readMarketCreated(reader) };
else if ([65, 124, 205, 139, 141, 132, 37, 58].every((byte, index) => discriminator[index] === byte)) event = { kind: "MarketFeedChanged", value: readMarketFeedChanged(reader) };
else if ([170, 51, 74, 147, 116, 168, 217, 251].every((byte, index) => discriminator[index] === byte)) event = { kind: "MarketUpdated", value: readMarketUpdated(reader) };
else if ([166, 172, 97, 9, 77, 76, 189, 109].every((byte, index) => discriminator[index] === byte)) event = { kind: "Opened", value: readOpened(reader) };
else if ([118, 163, 159, 227, 130, 97, 108, 76].every((byte, index) => discriminator[index] === byte)) event = { kind: "PassCancelled", value: readPassCancelled(reader) };
else if ([95, 153, 214, 34, 229, 159, 86, 144].every((byte, index) => discriminator[index] === byte)) event = { kind: "PassConfirmed", value: readPassConfirmed(reader) };
else if ([217, 131, 13, 241, 233, 18, 228, 15].every((byte, index) => discriminator[index] === byte)) event = { kind: "PassFinalized", value: readPassFinalized(reader) };
else if ([222, 33, 164, 119, 4, 189, 20, 227].every((byte, index) => discriminator[index] === byte)) event = { kind: "PassRejected", value: readPassRejected(reader) };
else if ([206, 130, 251, 227, 33, 49, 9, 167].every((byte, index) => discriminator[index] === byte)) event = { kind: "PassRequested", value: readPassRequested(reader) };
else if ([1, 136, 235, 125, 243, 113, 123, 224].every((byte, index) => discriminator[index] === byte)) event = { kind: "PassVetoed", value: readPassVetoed(reader) };
else if ([12, 10, 153, 247, 60, 115, 137, 69].every((byte, index) => discriminator[index] === byte)) event = { kind: "PausedChanged", value: readPausedChanged(reader) };
else if ([123, 52, 118, 23, 154, 234, 206, 41].every((byte, index) => discriminator[index] === byte)) event = { kind: "PhaseAdvanced", value: readPhaseAdvanced(reader) };
else if ([126, 104, 27, 112, 104, 208, 15, 91].every((byte, index) => discriminator[index] === byte)) event = { kind: "RuleSetCreated", value: readRuleSetCreated(reader) };
else if ([211, 35, 232, 163, 3, 7, 206, 232].every((byte, index) => discriminator[index] === byte)) event = { kind: "ViolationFail", value: readViolationFail(reader) };
else if ([107, 49, 227, 83, 2, 62, 60, 208].every((byte, index) => discriminator[index] === byte)) event = { kind: "WalletBanned", value: readWalletBanned(reader) };
else if ([142, 178, 25, 18, 247, 67, 115, 236].every((byte, index) => discriminator[index] === byte)) event = { kind: "WalletUnbanned", value: readWalletUnbanned(reader) };
else throw new DecodeError("InvalidDiscriminator");
reader.finish(); return event; }
export interface ProgramErrorInfo { code: number; name: string; message: string; }
const errors = {"lev": [{"code": 6000, "name": "Unauthorized", "msg": "wrong signer for an admin or evaluator instruction"}, {"code": 6001, "name": "Paused", "msg": "sector paused"}, {"code": 6002, "name": "WalletCapReached", "msg": "5 active accounts already"}, {"code": 6003, "name": "InvalidTier", "msg": "tier index not in the rule set"}, {"code": 6004, "name": "AccountNotActive", "msg": "account status is not Active"}, {"code": 6005, "name": "AccountLocked", "msg": "exposure-increasing fill while the account is locked"}, {"code": 6006, "name": "MarketUnknown", "msg": "market account missing or wrong"}, {"code": 6007, "name": "BadSequence", "msg": "first_seq or prev_hash mismatch"}, {"code": 6008, "name": "TimeBackwards", "msg": "event time before the last batch or the previous event"}, {"code": 6009, "name": "TimeInFuture", "msg": "event time beyond now + 2 s"}, {"code": 6010, "name": "BadPriceProof", "msg": "price proof feed id, value or age check failed"}, {"code": 6011, "name": "PnlMismatch", "msg": "Close.pnl differs from the program's computation"}, {"code": 6012, "name": "QuickMismatch", "msg": "quick or credited amount is wrong"}, {"code": 6013, "name": "FeeInvalid", "msg": "negative fee amount"}, {"code": 6014, "name": "TightStartInvalid", "msg": "tight-mode start check failed"}, {"code": 6015, "name": "FloorFormulaMismatch", "msg": "l_level does not follow the formula, or fell"}, {"code": 6016, "name": "BreachInvalid", "msg": "breach check failed"}, {"code": 6017, "name": "FailInvalid", "msg": "fail check failed"}, {"code": 6018, "name": "QuickLimitExceeded", "msg": "quick profit above the limit without a fail"}, {"code": 6019, "name": "PassPending", "msg": "journal posted while a pass is pending"}, {"code": 6020, "name": "NotFlat", "msg": "account is not flat"}, {"code": 6021, "name": "TargetNotReached", "msg": "balance is below the pass target"}, {"code": 6022, "name": "NoPendingPass", "msg": "no pending pass in the required state"}, {"code": 6023, "name": "PassDelayNotElapsed", "msg": "pass delay has not elapsed"}, {"code": 6024, "name": "DailyPayoutCapReached", "msg": "daily payout cap reached"}, {"code": 6025, "name": "PayoutNotAccepted", "msg": "vault did not accept the payout"}, {"code": 6026, "name": "ReturnDataInvalid", "msg": "vault return data missing or from the wrong program"}, {"code": 6027, "name": "ResetNotAllowed", "msg": "previous account is not locally Failed"}, {"code": 6028, "name": "WrongPhase", "msg": "operation not valid in this phase"}, {"code": 6029, "name": "MathOverflow", "msg": "arithmetic overflow"}, {"code": 6030, "name": "CloseTooEarly", "msg": "account closed before 7 days in a terminal state"}, {"code": 6031, "name": "RuleSetMissing", "msg": "rule set version not found"}, {"code": 6032, "name": "BatchTooLarge", "msg": "more than 8 events or 3 proofs in a batch"}, {"code": 6033, "name": "CancelTooEarly", "msg": "cancel_pass before 1 hour"}, {"code": 6034, "name": "InvalidLimits", "msg": "pass delay outside 1 to 6 days, or zero cap or zero window"}, {"code": 6035, "name": "WalletBanned", "msg": "wallet is banned"}, {"code": 6036, "name": "EvidenceMissing", "msg": "evidence hash is missing or zero"}, {"code": 6037, "name": "AccountHeld", "msg": "account is held for review"}, {"code": 6038, "name": "NotHeld", "msg": "account is not held"}, {"code": 6039, "name": "InvalidFlag", "msg": "a flag byte is not 0 or 1"}, {"code": 6040, "name": "InvalidTokenAccount", "msg": "token account has the wrong owner or mint"}, {"code": 6041, "name": "InvalidVaultProgram", "msg": "vault program account does not match the configured vault"}, {"code": 6042, "name": "EngineStateMismatch", "msg": "stored account fields disagree with the engine state"}, {"code": 6043, "name": "BadPrevHash", "msg": "batch.prev_hash is not the stored journal_hash"}, {"code": 6044, "name": "EmptyBatch", "msg": "the batch has no events"}, {"code": 6045, "name": "BatchMalformed", "msg": "the batch bytes do not decode (truncated, trailing bytes, unknown tag or enum value, bad boolean)"}, {"code": 6046, "name": "ProofIndexOutOfRange", "msg": "an event refers to a proof index that does not exist"}, {"code": 6047, "name": "ProofMissing", "msg": "a decisive event carries no price proof"}, {"code": 6048, "name": "ProofWrongFeed", "msg": "proof feed id is not the market's current feed"}, {"code": 6049, "name": "ProofTooOld", "msg": "proof is older than the market's max age"}, {"code": 6050, "name": "ProofInFuture", "msg": "proof is more than 2 s ahead of the event"}, {"code": 6051, "name": "ProofUnknownSource", "msg": "proof source is not supported"}, {"code": 6052, "name": "ProofMockNotAllowed", "msg": "mock proofs are only accepted by the localnet build"}, {"code": 6053, "name": "ProofBadSignedUpdate", "msg": "proof signed_update has the wrong shape for its source"}, {"code": 6054, "name": "ProofValueInvalid", "msg": "proof value is not a positive price that fits"}, {"code": 6055, "name": "EventPriceMismatch", "msg": "event price differs from the price derived from the proof and the spread"}, {"code": 6056, "name": "PriceInvalid", "msg": "an event price is zero"}, {"code": 6057, "name": "MarketDisabled", "msg": "market is disabled"}, {"code": 6058, "name": "MarketReduceOnly", "msg": "market is reduce-only: opening or adding is refused"}, {"code": 6059, "name": "MarketClosed", "msg": "market is outside its session windows"}, {"code": 6060, "name": "QuantityInvalid", "msg": "quantity is zero, off the step or below the minimum"}, {"code": 6061, "name": "TimerInvalid", "msg": "close timer_start is after the close time"}, {"code": 6062, "name": "CreditMismatch", "msg": "credited amount is wrong"}, {"code": 6063, "name": "TightAlreadyOn", "msg": "tight mode is already on"}, {"code": 6064, "name": "TightNotOn", "msg": "tight mode is not on"}, {"code": 6065, "name": "TightStartPOpen", "msg": "open profit is not above 1% of S"}, {"code": 6066, "name": "TightStartGPeak", "msg": "g_peak is negative or above the open profit"}, {"code": 6067, "name": "TightStartR", "msg": "r differs from the closed balance"}, {"code": 6068, "name": "TightStartLStart", "msg": "l_start differs from min(static floor + 4% S, r)"}, {"code": 6069, "name": "TightStartLLevel", "msg": "l_level differs from the tight-start formula"}, {"code": 6070, "name": "FloorNotRaised", "msg": "g_peak is not above the stored peak"}, {"code": 6071, "name": "FloorLLevel", "msg": "l_level differs from the ratchet formula"}, {"code": 6072, "name": "TightEndNotFlat", "msg": "TightEnd in a batch that does not end flat"}, {"code": 6073, "name": "TightNotEnded", "msg": "batch ends flat but tight mode is still on"}, {"code": 6074, "name": "BreachLLevel", "msg": "breach l_level differs from the stored tight floor"}, {"code": 6075, "name": "BreachBalance", "msg": "breach b_after differs from the closed balance"}, {"code": 6076, "name": "BreachNotBelowFloor", "msg": "breach balance is above the tight floor"}, {"code": 6077, "name": "BreachBelowStaticFloor", "msg": "breach balance is at or below the static floor (that is a fail)"}, {"code": 6078, "name": "BreachNotFlat", "msg": "breach in a batch that does not end flat"}, {"code": 6079, "name": "FailEventNotAllowed", "msg": "Fail events are only posted through report_fail"}, {"code": 6080, "name": "MetaMissing", "msg": "the batch has no Meta event"}, {"code": 6081, "name": "MetaNotLast", "msg": "Meta is not the last event"}, {"code": 6082, "name": "MetaTwice", "msg": "the batch has more than one Meta event"}, {"code": 6083, "name": "EngineVersionMismatch", "msg": "Meta engine_version differs from the program's engine"}, {"code": 6084, "name": "PassAlreadyPending", "msg": "a pass is already requested or confirmed"}, {"code": 6085, "name": "TightModeOn", "msg": "tight mode is on"}, {"code": 6086, "name": "PhaseFailed", "msg": "the phase is failed (static floor or quick limit)"}, {"code": 6087, "name": "RejectReasonInvalid", "msg": "reject reason is not 0 (NotFlat), 1 (JournalBehind), 2 (TargetNotReached) or 3 (Other)"}, {"code": 6088, "name": "PayoutTallyInvalid", "msg": "the payout tally account does not parse"}, {"code": 6089, "name": "MustReportFail", "msg": "the batch ends flat at or below the static floor: use report_fail"}, {"code": 6090, "name": "FailReasonInvalid", "msg": "fail reason is not 0 (StaticFloor) or 1 (PhaseQuick)"}, {"code": 6091, "name": "FailReasonMismatch", "msg": "the Fail event's reason differs from the argument"}, {"code": 6092, "name": "FailMissing", "msg": "report_fail needs a Fail event"}, {"code": 6093, "name": "FailTwice", "msg": "the batch has more than one Fail event"}, {"code": 6094, "name": "FailNotBeforeMeta", "msg": "the Fail event is not the one right before Meta"}, {"code": 6095, "name": "FailNotFlat", "msg": "a failing batch must end flat"}, {"code": 6096, "name": "FailBalanceMismatch", "msg": "Fail.b_after differs from the closed balance"}, {"code": 6097, "name": "FailStaticFloorNotReached", "msg": "closed balance is above the static floor"}, {"code": 6098, "name": "FailQuickNotExceeded", "msg": "the quick tally is not above 0.028 S"}, {"code": 6099, "name": "QuickLimitNeedsPhaseQuick", "msg": "the quick tally is above the limit: the fail reason must be PhaseQuick"}, {"code": 6100, "name": "AlreadyHeld", "msg": "the account is already held"}, {"code": 6101, "name": "WalletHasHeldAccount", "msg": "the wallet has a held account"}, {"code": 6102, "name": "AccountNotTerminal", "msg": "the account is not in a terminal state"}, {"code": 6103, "name": "InvalidVaultAccount", "msg": "vault account is not the owned PDA of this challenge"}, {"code": 6104, "name": "ResetTierInvalid", "msg": "reset price: not exactly one tier has the failed account's size"}, {"code": 6105, "name": "ResetPhaseOutOfRange", "msg": "reset price: the failed phase is beyond the reset ladder"}, {"code": 6106, "name": "ResetPriceOverflow", "msg": "reset price: the price does not fit in a u64"}, {"code": 6107, "name": "AccountAlreadyReset", "msg": "the previous account was already reset"}, {"code": 6108, "name": "ViolationNoReset", "msg": "an account failed for a violation can never be reset"}, {"code": 6109, "name": "MarketUnpriced", "msg": "the market has no half-spread in the account's rule set: an exposure-increasing fill is refused"}, {"code": 6110, "name": "ReviewPending", "msg": "the account failed while held: both admins must release the hold or fail it for a violation first"}], "vault": [{"code": 6000, "name": "Unauthorized", "msg": "sector_authority does not match the registered product's derived CPI authority"}, {"code": 6001, "name": "ProductNotActive", "msg": "product is not active"}, {"code": 6002, "name": "MissingMultisigSignature", "msg": "both sl8_admin and rov_admin must sign and match the configured admin pubkeys"}, {"code": 6003, "name": "ProductAlreadyRegistered", "msg": "a product with this product_program_id is already registered"}, {"code": 6004, "name": "TooManyChallengeSizes", "msg": "challenge_sizes exceeds MAX_CHALLENGE_SIZES"}, {"code": 6005, "name": "InvalidTraderStatus", "msg": "trader state is not in a status that allows this action"}, {"code": 6006, "name": "InvalidChallengeTier", "msg": "(account_size, amount) is not a challenge tier registered for this product"}, {"code": 6007, "name": "WrongAmount", "msg": "amount does not match the required price"}, {"code": 6008, "name": "PayoutCapReached", "msg": "payout cap for this challenge has been reached"}, {"code": 6009, "name": "RequestIdMismatch", "msg": "proposed_request_id does not match the vault's expected next request id"}, {"code": 6010, "name": "NotAbandonable", "msg": "challenge is not past its inactivity window"}, {"code": 6011, "name": "ResetNotAllowed", "msg": "this record cannot be reset (not Failed, or already reset once)"}, {"code": 6012, "name": "InvalidResetPhase", "msg": "reset_phase is outside the product's reset price table"}, {"code": 6013, "name": "TooManyResetPhases", "msg": "reset_price_bps exceeds MAX_RESET_PHASES"}, {"code": 6014, "name": "ProductAlreadyPaused", "msg": "product is already paused"}, {"code": 6015, "name": "ZeroAmount", "msg": "amount must be greater than zero"}, {"code": 6016, "name": "MathOverflow", "msg": "arithmetic overflow"}, {"code": 6017, "name": "InvalidMint", "msg": "mint is not a valid classic-SPL Mint, or is not one of the vault's mints"}, {"code": 6018, "name": "DuplicateMint", "msg": "usdc_mint and usdt_mint must be two different mints"}, {"code": 6019, "name": "InvalidDecimals", "msg": "mint must have exactly 6 decimals"}, {"code": 6020, "name": "WrongTokenProgram", "msg": "account is not owned by the classic SPL Token program"}, {"code": 6021, "name": "InvalidTokenAccount", "msg": "token account has the wrong owner or mint for this payment"}, {"code": 6022, "name": "TraderWalletMismatch", "msg": "trader must be the same wallet as the trader_wallet argument"}, {"code": 6023, "name": "InsufficientTokenBalance", "msg": "trader's token account does not hold enough to pay this amount"}, {"code": 6024, "name": "InvalidFeeSplit", "msg": "the product's fee_split_bps is above 10_000"}, {"code": 6025, "name": "CycleInProgress", "msg": "a heartbeat cycle is already in progress"}, {"code": 6026, "name": "NoCycleInProgress", "msg": "no heartbeat cycle is in progress"}, {"code": 6027, "name": "HeartbeatTooEarly", "msg": "the minimum gap since the last heartbeat cycle started has not elapsed"}, {"code": 6028, "name": "CycleIncomplete", "msg": "not every eligible claim has been processed this cycle"}, {"code": 6029, "name": "ClaimNotEligible", "msg": "claim is not eligible for this cycle (created during it)"}, {"code": 6030, "name": "ClaimAlreadySettled", "msg": "claim was already processed this cycle"}, {"code": 6031, "name": "InvalidClaim", "msg": "not a valid payout claim: wrong owner, layout or address, or a malformed batch"}, {"code": 6032, "name": "BatchTooLarge", "msg": "too many claims in one settle_claims batch"}, {"code": 6033, "name": "EmptyBatch", "msg": "settle_claims needs at least one claim"}, {"code": 6034, "name": "InvalidTally", "msg": "the payout_tally account is not the product's canonical payout-tally address"}, {"code": 6035, "name": "BondTermInvalid", "msg": "not a valid bond term"}, {"code": 6036, "name": "BondBelowMinimum", "msg": "bond principal is below the minimum"}, {"code": 6037, "name": "BondWalletCapExceeded", "msg": "this deposit would take the wallet above its open-principal cap"}, {"code": 6038, "name": "BondGlobalCapExceeded", "msg": "this deposit would take the vault above its global open-principal cap"}, {"code": 6039, "name": "BondLocked", "msg": "the bond is still inside its hard lock period"}, {"code": 6040, "name": "InvalidBondPosition", "msg": "not a valid bond position for this depositor and index"}, {"code": 6041, "name": "BondIndexMismatch", "msg": "deposit_index does not match the wallet's next bond index"}, {"code": 6042, "name": "WithdrawalExceedsReserve", "msg": "withdrawal exceeds what the pool's 25% reserve leaves available"}, {"code": 6043, "name": "ClaimsCeilingExceeded", "msg": "this request would take the vault's open claims above the hard ceiling"}, {"code": 6044, "name": "DuplicateChallengeSize", "msg": "two challenge sizes in the list have the same size; each size may appear only once"}]} as const;
export function decodeProgramError(config: DevelopmentConfig, program: PublicKey, code: number): ProgramErrorInfo | null {
validateDevelopmentConfig(config);
if (!Number.isSafeInteger(code) || code < 0 || code > 4294967295) return null;
const entries = program.equals(config.levProgramId) ? errors.lev : program.equals(config.vaultProgramId) ? errors.vault : [];
const value = entries.find(entry => entry.code === code);
return value ? { code, name: value.name, message: value.msg } : null; }
export const extendedProtocol = {
  "types": {
    "Session": {
      "fields": [
        {
          "name": "start_min",
          "type": "u16"
        },
        {
          "name": "end_min",
          "type": "u16"
        }
      ],
      "program": "lev",
      "category": "accounts",
      "discriminator": null
    },
    "SectorConfig": {
      "fields": [
        {
          "name": "admin_a",
          "type": "pubkey"
        },
        {
          "name": "admin_b",
          "type": "pubkey"
        },
        {
          "name": "evaluator",
          "type": "pubkey"
        },
        {
          "name": "vault_program",
          "type": "pubkey"
        },
        {
          "name": "sl8_wallet",
          "type": "pubkey"
        },
        {
          "name": "current_ruleset",
          "type": "u16"
        },
        {
          "name": "market_count",
          "type": "u16"
        },
        {
          "name": "paused",
          "type": "u8"
        },
        {
          "name": "bump",
          "type": "u8"
        },
        {
          "name": "pass_delay_secs",
          "docs": [
            "Seconds between `confirm_pass` and `finalize_pass` (default 172,800)."
          ],
          "type": "u32"
        },
        {
          "name": "max_payout_per_window",
          "docs": [
            "Daily payout cap in micro-USD."
          ],
          "type": "u64"
        },
        {
          "name": "window_secs",
          "docs": [
            "Payout window length in seconds (default 86,400)."
          ],
          "type": "u32"
        },
        {
          "name": "window_start",
          "type": "i64"
        },
        {
          "name": "window_total",
          "type": "u64"
        },
        {
          "name": "reserved",
          "type": {
            "array": [
              "u8",
              64
            ]
          }
        }
      ],
      "program": "lev",
      "category": "accounts",
      "discriminator": [
        153,
        185,
        194,
        58,
        5,
        92,
        90,
        64
      ]
    },
    "RuleSet": {
      "fields": [
        {
          "name": "version",
          "type": "u16"
        },
        {
          "name": "fee_bps",
          "docs": [
            "Swap-cost fee in basis points (launch: 40)."
          ],
          "type": "u16"
        },
        {
          "name": "tier_count",
          "type": "u8"
        },
        {
          "name": "ladder_len",
          "type": "u8"
        },
        {
          "name": "leverage_x",
          "docs": [
            "Maximum leverage per market class (launch: 50, 20, 20, 20, 10, 5, 5, 2)."
          ],
          "type": {
            "array": [
              "u16",
              8
            ]
          }
        },
        {
          "name": "holding_fee_e6",
          "docs": [
            "Holding fee per night per class, e6 of notional."
          ],
          "type": {
            "array": [
              "u32",
              8
            ]
          }
        },
        {
          "name": "commission_e6",
          "docs": [
            "Commission per class, e6 (PENDING numbers)."
          ],
          "type": {
            "array": [
              "u32",
              8
            ]
          }
        },
        {
          "name": "tier_size",
          "docs": [
            "Account sizes in micro-USD, strictly increasing over the first `tier_count`."
          ],
          "type": {
            "array": [
              "u64",
              10
            ]
          }
        },
        {
          "name": "tier_cost",
          "docs": [
            "Account prices in micro-USD, strictly increasing over the first `tier_count`."
          ],
          "type": {
            "array": [
              "u64",
              10
            ]
          }
        },
        {
          "name": "reset_ladder_bps",
          "docs": [
            "Reset price as bps of the tier cost, per phase, non-decreasing over the first `ladder_len`."
          ],
          "type": {
            "array": [
              "u16",
              5
            ]
          }
        },
        {
          "name": "spread_e6",
          "docs": [
            "Half-spread per market id, e6 (PENDING numbers)."
          ],
          "type": {
            "array": [
              "u16",
              128
            ]
          }
        },
        {
          "name": "bump",
          "type": "u8"
        },
        {
          "name": "reserved",
          "type": {
            "array": [
              "u8",
              31
            ]
          }
        }
      ],
      "program": "lev",
      "category": "accounts",
      "discriminator": [
        57,
        66,
        204,
        128,
        106,
        151,
        170,
        243
      ]
    },
    "Market": {
      "fields": [
        {
          "name": "market_id",
          "type": "u16"
        },
        {
          "name": "class",
          "docs": [
            "Market class 0..=7 (index into the rule set's per-class arrays). Fixed at creation."
          ],
          "type": "u8"
        },
        {
          "name": "status",
          "docs": [
            "0 disabled, 1 enabled, 2 reduce-only."
          ],
          "type": "u8"
        },
        {
          "name": "feed_id",
          "type": {
            "array": [
              "u8",
              32
            ]
          }
        },
        {
          "name": "max_age_secs",
          "type": "u16"
        },
        {
          "name": "qty_step",
          "docs": [
            "Quantity step and minimum, 1e-6 base units."
          ],
          "type": "u64"
        },
        {
          "name": "qty_min",
          "type": "u64"
        },
        {
          "name": "max_notional_usd",
          "docs": [
            "Per-position notional cap, micro-USD."
          ],
          "type": "u64"
        },
        {
          "name": "session_count",
          "type": "u8"
        },
        {
          "name": "sessions",
          "type": {
            "array": [
              {
                "defined": {
                  "name": "Session"
                }
              },
              6
            ]
          }
        },
        {
          "name": "quote_conv_market",
          "docs": [
            "Market whose price converts this market's quote currency to USD; 0xFFFF = none."
          ],
          "type": "u16"
        },
        {
          "name": "bump",
          "type": "u8"
        },
        {
          "name": "reserved",
          "type": {
            "array": [
              "u8",
              30
            ]
          }
        }
      ],
      "program": "lev",
      "category": "accounts",
      "discriminator": [
        219,
        190,
        213,
        55,
        0,
        227,
        198,
        154
      ]
    },
    "VaultState": {
      "fields": [
        {
          "name": "usdc_mint",
          "type": "pubkey"
        },
        {
          "name": "usdt_mint",
          "type": "pubkey"
        },
        {
          "name": "usdc_pool",
          "docs": [
            "Payout-pool token accounts (PDAs, token authority = this account)."
          ],
          "type": "pubkey"
        },
        {
          "name": "usdt_pool",
          "type": "pubkey"
        },
        {
          "name": "sl8_wallet",
          "docs": [
            "Owner of the SL8-side destination token accounts (`SL8_ADMIN_PUBKEY`)."
          ],
          "type": "pubkey"
        },
        {
          "name": "usdc_floor",
          "docs": [
            "Pool floors; written when a heartbeat cycle finalizes. Zero until then."
          ],
          "type": "u64"
        },
        {
          "name": "usdt_floor",
          "type": "u64"
        },
        {
          "name": "floor_updated_at",
          "docs": [
            "Time of the last `finalize_heartbeat`. Informational: never read on-chain."
          ],
          "type": "i64"
        },
        {
          "name": "open_claims_count",
          "docs": [
            "Number of open `PayoutClaim` accounts."
          ],
          "type": "u64"
        },
        {
          "name": "open_claims_total",
          "docs": [
            "Sum of `owed` over all open claims (6-decimal dollar units)."
          ],
          "type": "u64"
        },
        {
          "name": "marketing_withdrawn_usdc",
          "docs": [
            "Cumulative USDC taken by `admin_withdraw_marketing_funds`."
          ],
          "type": "u64"
        },
        {
          "name": "marketing_withdrawn_usdt",
          "docs": [
            "Cumulative USDT taken by `admin_withdraw_marketing_funds`."
          ],
          "type": "u64"
        },
        {
          "name": "bond_principal_open_total",
          "docs": [
            "Principal across ALL open bond positions (the global cap counter)."
          ],
          "type": "u64"
        },
        {
          "name": "bond_withdrawal_fees_retained",
          "docs": [
            "Cumulative bond withdrawal fees kept in the pools (informational): no tokens",
            "move when a withdrawal is requested, so the fee is simply not owed."
          ],
          "type": "u64"
        },
        {
          "name": "cycle_id",
          "docs": [
            "Id of the most recently BEGUN cycle; 0 = none yet."
          ],
          "type": "u64"
        },
        {
          "name": "cycle_started_at",
          "docs": [
            "Start time of that cycle; 0 = never started. The minimum gap between",
            "cycles is measured from here."
          ],
          "type": "i64"
        },
        {
          "name": "cycle_active",
          "type": "bool"
        },
        {
          "name": "cycle_owed_snapshot",
          "docs": [
            "`open_claims_total` when the cycle began."
          ],
          "type": "u64"
        },
        {
          "name": "cycle_available_snapshot",
          "docs": [
            "USDC pool + USDT pool balance when the cycle began."
          ],
          "type": "u64"
        },
        {
          "name": "cycle_eligible_count",
          "docs": [
            "`open_claims_count` when the cycle began: how many claims must be",
            "processed before the cycle may finalize."
          ],
          "type": "u64"
        },
        {
          "name": "cycle_processed_count",
          "type": "u64"
        },
        {
          "name": "bump",
          "type": "u8"
        }
      ],
      "program": "vault",
      "category": "accounts",
      "discriminator": [
        228,
        196,
        82,
        165,
        98,
        210,
        235,
        152
      ]
    },
    "AccountAbandoned": {
      "fields": [
        {
          "name": "account",
          "type": "pubkey"
        },
        {
          "name": "trader",
          "type": "pubkey"
        },
        {
          "name": "time",
          "type": "i64"
        }
      ],
      "program": "lev",
      "category": "events",
      "discriminator": [
        214,
        162,
        207,
        60,
        170,
        185,
        219,
        141
      ]
    },
    "AccountFailed": {
      "fields": [
        {
          "name": "account",
          "type": "pubkey"
        },
        {
          "name": "reason",
          "type": "u8"
        },
        {
          "name": "b",
          "type": "i64"
        },
        {
          "name": "seq",
          "type": "u64"
        },
        {
          "name": "journal_hash",
          "type": {
            "array": [
              "u8",
              32
            ]
          }
        }
      ],
      "program": "lev",
      "category": "events",
      "discriminator": [
        132,
        17,
        214,
        94,
        52,
        93,
        161,
        54
      ]
    },
    "AccountHeld": {
      "fields": [
        {
          "name": "account",
          "type": "pubkey"
        },
        {
          "name": "trader",
          "type": "pubkey"
        },
        {
          "name": "evidence_hash",
          "type": {
            "array": [
              "u8",
              32
            ]
          }
        }
      ],
      "program": "lev",
      "category": "events",
      "discriminator": [
        96,
        72,
        221,
        42,
        10,
        57,
        218,
        152
      ]
    },
    "AccountReset": {
      "fields": [
        {
          "name": "prev_account",
          "type": "pubkey"
        },
        {
          "name": "account",
          "type": "pubkey"
        },
        {
          "name": "trader",
          "type": "pubkey"
        },
        {
          "name": "prev_challenge_id",
          "type": "u64"
        },
        {
          "name": "challenge_id",
          "type": "u64"
        },
        {
          "name": "phase",
          "type": "u8"
        },
        {
          "name": "price",
          "type": "u64"
        },
        {
          "name": "fee",
          "type": "u64"
        },
        {
          "name": "payout_count",
          "type": "u64"
        },
        {
          "name": "time",
          "type": "i64"
        }
      ],
      "program": "lev",
      "category": "events",
      "discriminator": [
        124,
        143,
        144,
        228,
        12,
        116,
        90,
        28
      ]
    },
    "EvaluatorChanged": {
      "fields": [
        {
          "name": "old",
          "type": "pubkey"
        },
        {
          "name": "new",
          "type": "pubkey"
        }
      ],
      "program": "lev",
      "category": "events",
      "discriminator": [
        12,
        12,
        243,
        154,
        228,
        113,
        169,
        32
      ]
    },
    "EventLog": {
      "fields": [
        {
          "name": "account",
          "type": "pubkey"
        },
        {
          "name": "seq",
          "type": "u64"
        },
        {
          "name": "event_bytes",
          "type": "bytes"
        },
        {
          "name": "proof_bytes",
          "type": "bytes"
        }
      ],
      "program": "lev",
      "category": "events",
      "discriminator": [
        231,
        114,
        158,
        102,
        113,
        250,
        51,
        152
      ]
    },
    "HoldReleased": {
      "fields": [
        {
          "name": "account",
          "type": "pubkey"
        },
        {
          "name": "trader",
          "type": "pubkey"
        }
      ],
      "program": "lev",
      "category": "events",
      "discriminator": [
        168,
        49,
        116,
        33,
        191,
        86,
        197,
        90
      ]
    },
    "LimitsChanged": {
      "fields": [
        {
          "name": "old_pass_delay_secs",
          "type": "u32"
        },
        {
          "name": "old_max_payout_per_window",
          "type": "u64"
        },
        {
          "name": "old_window_secs",
          "type": "u32"
        },
        {
          "name": "new_pass_delay_secs",
          "type": "u32"
        },
        {
          "name": "new_max_payout_per_window",
          "type": "u64"
        },
        {
          "name": "new_window_secs",
          "type": "u32"
        }
      ],
      "program": "lev",
      "category": "events",
      "discriminator": [
        124,
        11,
        98,
        161,
        150,
        103,
        33,
        110
      ]
    },
    "MarketCreated": {
      "fields": [
        {
          "name": "market_id",
          "type": "u16"
        },
        {
          "name": "class",
          "type": "u8"
        },
        {
          "name": "feed_id",
          "type": {
            "array": [
              "u8",
              32
            ]
          }
        }
      ],
      "program": "lev",
      "category": "events",
      "discriminator": [
        88,
        184,
        130,
        231,
        226,
        84,
        6,
        58
      ]
    },
    "MarketFeedChanged": {
      "fields": [
        {
          "name": "market_id",
          "type": "u16"
        },
        {
          "name": "old_feed",
          "type": {
            "array": [
              "u8",
              32
            ]
          }
        },
        {
          "name": "new_feed",
          "type": {
            "array": [
              "u8",
              32
            ]
          }
        },
        {
          "name": "slot",
          "type": "u64"
        }
      ],
      "program": "lev",
      "category": "events",
      "discriminator": [
        65,
        124,
        205,
        139,
        141,
        132,
        37,
        58
      ]
    },
    "MarketUpdated": {
      "fields": [
        {
          "name": "market_id",
          "type": "u16"
        }
      ],
      "program": "lev",
      "category": "events",
      "discriminator": [
        170,
        51,
        74,
        147,
        116,
        168,
        217,
        251
      ]
    },
    "Opened": {
      "fields": [
        {
          "name": "account",
          "type": "pubkey"
        },
        {
          "name": "trader",
          "type": "pubkey"
        },
        {
          "name": "challenge_id",
          "type": "u64"
        },
        {
          "name": "size_s",
          "type": "u64"
        },
        {
          "name": "tier_index",
          "type": "u8"
        },
        {
          "name": "phase",
          "type": "u8"
        },
        {
          "name": "ruleset_version",
          "type": "u16"
        },
        {
          "name": "genesis_hash",
          "type": {
            "array": [
              "u8",
              32
            ]
          }
        },
        {
          "name": "time",
          "type": "i64"
        }
      ],
      "program": "lev",
      "category": "events",
      "discriminator": [
        166,
        172,
        97,
        9,
        77,
        76,
        189,
        109
      ]
    },
    "PassCancelled": {
      "fields": [
        {
          "name": "account",
          "type": "pubkey"
        },
        {
          "name": "phase",
          "type": "u8"
        },
        {
          "name": "time",
          "type": "i64"
        }
      ],
      "program": "lev",
      "category": "events",
      "discriminator": [
        118,
        163,
        159,
        227,
        130,
        97,
        108,
        76
      ]
    },
    "PassConfirmed": {
      "fields": [
        {
          "name": "account",
          "type": "pubkey"
        },
        {
          "name": "phase",
          "type": "u8"
        },
        {
          "name": "amount",
          "type": "u64"
        },
        {
          "name": "b",
          "type": "i64"
        },
        {
          "name": "seq",
          "type": "u64"
        },
        {
          "name": "journal_hash",
          "type": {
            "array": [
              "u8",
              32
            ]
          }
        },
        {
          "name": "eligible_at",
          "type": "i64"
        }
      ],
      "program": "lev",
      "category": "events",
      "discriminator": [
        95,
        153,
        214,
        34,
        229,
        159,
        86,
        144
      ]
    },
    "PassFinalized": {
      "fields": [
        {
          "name": "account",
          "type": "pubkey"
        },
        {
          "name": "phase",
          "type": "u8"
        },
        {
          "name": "to_phase",
          "type": "u8"
        },
        {
          "name": "amount",
          "type": "u64"
        },
        {
          "name": "request_id",
          "type": "u64"
        },
        {
          "name": "tally_count",
          "type": "u64"
        },
        {
          "name": "tally_total",
          "type": "u64"
        },
        {
          "name": "window_total",
          "type": "u64"
        },
        {
          "name": "time",
          "type": "i64"
        }
      ],
      "program": "lev",
      "category": "events",
      "discriminator": [
        217,
        131,
        13,
        241,
        233,
        18,
        228,
        15
      ]
    },
    "PassRejected": {
      "fields": [
        {
          "name": "account",
          "type": "pubkey"
        },
        {
          "name": "phase",
          "type": "u8"
        },
        {
          "name": "reason",
          "type": "u8"
        }
      ],
      "program": "lev",
      "category": "events",
      "discriminator": [
        222,
        33,
        164,
        119,
        4,
        189,
        20,
        227
      ]
    },
    "PassRequested": {
      "fields": [
        {
          "name": "account",
          "type": "pubkey"
        },
        {
          "name": "phase",
          "type": "u8"
        },
        {
          "name": "amount",
          "type": "u64"
        },
        {
          "name": "b",
          "type": "i64"
        },
        {
          "name": "seq",
          "type": "u64"
        },
        {
          "name": "journal_hash",
          "type": {
            "array": [
              "u8",
              32
            ]
          }
        },
        {
          "name": "time",
          "type": "i64"
        }
      ],
      "program": "lev",
      "category": "events",
      "discriminator": [
        206,
        130,
        251,
        227,
        33,
        49,
        9,
        167
      ]
    },
    "PassVetoed": {
      "fields": [
        {
          "name": "account",
          "type": "pubkey"
        },
        {
          "name": "phase",
          "type": "u8"
        },
        {
          "name": "admin_a",
          "type": "pubkey"
        },
        {
          "name": "admin_b",
          "type": "pubkey"
        },
        {
          "name": "slot",
          "type": "u64"
        }
      ],
      "program": "lev",
      "category": "events",
      "discriminator": [
        1,
        136,
        235,
        125,
        243,
        113,
        123,
        224
      ]
    },
    "PausedChanged": {
      "fields": [
        {
          "name": "paused",
          "type": "bool"
        }
      ],
      "program": "lev",
      "category": "events",
      "discriminator": [
        12,
        10,
        153,
        247,
        60,
        115,
        137,
        69
      ]
    },
    "PhaseAdvanced": {
      "fields": [
        {
          "name": "account",
          "type": "pubkey"
        },
        {
          "name": "from_phase",
          "type": "u8"
        },
        {
          "name": "to_phase",
          "type": "u8"
        },
        {
          "name": "time",
          "type": "i64"
        }
      ],
      "program": "lev",
      "category": "events",
      "discriminator": [
        123,
        52,
        118,
        23,
        154,
        234,
        206,
        41
      ]
    },
    "RuleSetCreated": {
      "fields": [
        {
          "name": "version",
          "type": "u16"
        }
      ],
      "program": "lev",
      "category": "events",
      "discriminator": [
        126,
        104,
        27,
        112,
        104,
        208,
        15,
        91
      ]
    },
    "ViolationFail": {
      "fields": [
        {
          "name": "account",
          "type": "pubkey"
        },
        {
          "name": "trader",
          "type": "pubkey"
        },
        {
          "name": "evidence_hash",
          "type": {
            "array": [
              "u8",
              32
            ]
          }
        }
      ],
      "program": "lev",
      "category": "events",
      "discriminator": [
        211,
        35,
        232,
        163,
        3,
        7,
        206,
        232
      ]
    },
    "WalletBanned": {
      "fields": [
        {
          "name": "trader",
          "type": "pubkey"
        },
        {
          "name": "evidence_hash",
          "type": {
            "array": [
              "u8",
              32
            ]
          }
        }
      ],
      "program": "lev",
      "category": "events",
      "discriminator": [
        107,
        49,
        227,
        83,
        2,
        62,
        60,
        208
      ]
    },
    "WalletUnbanned": {
      "fields": [
        {
          "name": "trader",
          "type": "pubkey"
        }
      ],
      "program": "lev",
      "category": "events",
      "discriminator": [
        142,
        178,
        25,
        18,
        247,
        67,
        115,
        236
      ]
    }
  },
  "instructions": {
    "open_account": {
      "name": "open_account",
      "discriminator": [
        101,
        152,
        91,
        243,
        176,
        36,
        189,
        101
      ],
      "accounts": [
        {
          "name": "trader",
          "docs": [
            "The buyer. Signs the token transfers and is the `trader_wallet` of the vault record."
          ],
          "writable": true,
          "signer": true
        },
        {
          "name": "payer",
          "docs": [
            "Pays the rent of the new accounts. Must be the trader (checked in the handler)."
          ],
          "writable": true,
          "signer": true
        },
        {
          "name": "config",
          "pda": {
            "seeds": [
              {
                "kind": "const",
                "value": [
                  99,
                  111,
                  110,
                  102,
                  105,
                  103
                ]
              }
            ]
          }
        },
        {
          "name": "ruleset",
          "docs": [
            "The rule set of `config.current_ruleset` (version checked in the handler)."
          ]
        },
        {
          "name": "wallet",
          "writable": true,
          "pda": {
            "seeds": [
              {
                "kind": "const",
                "value": [
                  119,
                  97,
                  108,
                  108,
                  101,
                  116
                ]
              },
              {
                "kind": "account",
                "path": "trader"
              }
            ]
          }
        },
        {
          "name": "trading_account",
          "writable": true,
          "pda": {
            "seeds": [
              {
                "kind": "const",
                "value": [
                  97,
                  99,
                  99,
                  116
                ]
              },
              {
                "kind": "account",
                "path": "trader"
              },
              {
                "kind": "account",
                "path": "wallet.next_challenge_id",
                "account": "WalletProfile"
              }
            ]
          }
        },
        {
          "name": "sector_authority",
          "pda": {
            "seeds": [
              {
                "kind": "const",
                "value": [
                  115,
                  101,
                  116,
                  108,
                  56,
                  95,
                  115,
                  101,
                  99,
                  116,
                  111,
                  114,
                  95,
                  97,
                  117,
                  116,
                  104,
                  111,
                  114,
                  105,
                  116,
                  121
                ]
              }
            ]
          }
        },
        {
          "name": "vault_program"
        },
        {
          "name": "product_registry",
          "writable": true
        },
        {
          "name": "vault_trader_state",
          "writable": true
        },
        {
          "name": "vault_state"
        },
        {
          "name": "trader_token_account",
          "writable": true
        },
        {
          "name": "mint",
          "docs": [
            "The stablecoin; the vault accepts only its own two mints and rejects the rest."
          ]
        },
        {
          "name": "pool_token_account",
          "writable": true
        },
        {
          "name": "vault_sl8_token_account",
          "writable": true
        },
        {
          "name": "fee_token_account",
          "docs": [
            "Receives the 0.4% swap-cost fee: a `mint` token account owned by `config.sl8_wallet`."
          ],
          "writable": true
        },
        {
          "name": "token_program",
          "address": "TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA"
        },
        {
          "name": "system_program",
          "address": "11111111111111111111111111111111"
        },
        {
          "name": "event_authority",
          "pda": {
            "seeds": [
              {
                "kind": "const",
                "value": [
                  95,
                  95,
                  101,
                  118,
                  101,
                  110,
                  116,
                  95,
                  97,
                  117,
                  116,
                  104,
                  111,
                  114,
                  105,
                  116,
                  121
                ]
              }
            ]
          }
        },
        {
          "name": "program"
        }
      ],
      "args": [
        {
          "name": "tier_index",
          "type": "u8"
        }
      ]
    },
    "reset_account": {
      "name": "reset_account",
      "discriminator": [
        17,
        72,
        171,
        223,
        38,
        215,
        14,
        110
      ],
      "accounts": [
        {
          "name": "trader",
          "docs": [
            "The trader. Signs the token transfers and is the `trader_wallet` of both vault records."
          ],
          "writable": true,
          "signer": true
        },
        {
          "name": "payer",
          "docs": [
            "Pays the rent of the new accounts. Must be the trader (checked in the handler)."
          ],
          "writable": true,
          "signer": true
        },
        {
          "name": "config",
          "pda": {
            "seeds": [
              {
                "kind": "const",
                "value": [
                  99,
                  111,
                  110,
                  102,
                  105,
                  103
                ]
              }
            ]
          }
        },
        {
          "name": "ruleset",
          "docs": [
            "The rule set of `config.current_ruleset` (version checked in the handler): the fee rate and the snapshot of the new account."
          ]
        },
        {
          "name": "wallet",
          "docs": [
            "The wallet must exist: a Failed account of this trader is what is being reset."
          ],
          "writable": true,
          "pda": {
            "seeds": [
              {
                "kind": "const",
                "value": [
                  119,
                  97,
                  108,
                  108,
                  101,
                  116
                ]
              },
              {
                "kind": "account",
                "path": "trader"
              }
            ]
          }
        },
        {
          "name": "prev_trading_account",
          "docs": [
            "The Failed account being reset. Marked reset (`reset_at`) in the same instruction."
          ],
          "writable": true,
          "pda": {
            "seeds": [
              {
                "kind": "const",
                "value": [
                  97,
                  99,
                  99,
                  116
                ]
              },
              {
                "kind": "account",
                "path": "prev_trading_account.trader",
                "account": "TradingAccount"
              },
              {
                "kind": "account",
                "path": "prev_trading_account.challenge_id",
                "account": "TradingAccount"
              }
            ]
          }
        },
        {
          "name": "trading_account",
          "writable": true,
          "pda": {
            "seeds": [
              {
                "kind": "const",
                "value": [
                  97,
                  99,
                  99,
                  116
                ]
              },
              {
                "kind": "account",
                "path": "trader"
              },
              {
                "kind": "account",
                "path": "wallet.next_challenge_id",
                "account": "WalletProfile"
              }
            ]
          }
        },
        {
          "name": "sector_authority",
          "pda": {
            "seeds": [
              {
                "kind": "const",
                "value": [
                  115,
                  101,
                  116,
                  108,
                  56,
                  95,
                  115,
                  101,
                  99,
                  116,
                  111,
                  114,
                  95,
                  97,
                  117,
                  116,
                  104,
                  111,
                  114,
                  105,
                  116,
                  121
                ]
              }
            ]
          }
        },
        {
          "name": "vault_program"
        },
        {
          "name": "product_registry",
          "docs": [
            "(`vault_view::check_registry`) before its tier list and ladder are used; the vault verifies it again."
          ],
          "writable": true
        },
        {
          "name": "vault_trader_state",
          "writable": true
        },
        {
          "name": "prev_vault_trader_state",
          "docs": [
            "reset-used by the vault."
          ],
          "writable": true
        },
        {
          "name": "vault_state"
        },
        {
          "name": "trader_token_account",
          "writable": true
        },
        {
          "name": "mint",
          "docs": [
            "The stablecoin; the vault accepts only its own two mints and rejects the rest."
          ]
        },
        {
          "name": "pool_token_account",
          "writable": true
        },
        {
          "name": "vault_sl8_token_account",
          "writable": true
        },
        {
          "name": "fee_token_account",
          "docs": [
            "Receives the 0.4% swap-cost fee: a `mint` token account owned by `config.sl8_wallet`."
          ],
          "writable": true
        },
        {
          "name": "token_program",
          "address": "TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA"
        },
        {
          "name": "system_program",
          "address": "11111111111111111111111111111111"
        },
        {
          "name": "event_authority",
          "pda": {
            "seeds": [
              {
                "kind": "const",
                "value": [
                  95,
                  95,
                  101,
                  118,
                  101,
                  110,
                  116,
                  95,
                  97,
                  117,
                  116,
                  104,
                  111,
                  114,
                  105,
                  116,
                  121
                ]
              }
            ]
          }
        },
        {
          "name": "program"
        }
      ],
      "args": [
        {
          "name": "prev_challenge_id",
          "type": "u64"
        }
      ]
    }
  },
  "errors": {
    "lev": [
      {
        "code": 6000,
        "name": "Unauthorized",
        "msg": "wrong signer for an admin or evaluator instruction"
      },
      {
        "code": 6001,
        "name": "Paused",
        "msg": "sector paused"
      },
      {
        "code": 6002,
        "name": "WalletCapReached",
        "msg": "5 active accounts already"
      },
      {
        "code": 6003,
        "name": "InvalidTier",
        "msg": "tier index not in the rule set"
      },
      {
        "code": 6004,
        "name": "AccountNotActive",
        "msg": "account status is not Active"
      },
      {
        "code": 6005,
        "name": "AccountLocked",
        "msg": "exposure-increasing fill while the account is locked"
      },
      {
        "code": 6006,
        "name": "MarketUnknown",
        "msg": "market account missing or wrong"
      },
      {
        "code": 6007,
        "name": "BadSequence",
        "msg": "first_seq or prev_hash mismatch"
      },
      {
        "code": 6008,
        "name": "TimeBackwards",
        "msg": "event time before the last batch or the previous event"
      },
      {
        "code": 6009,
        "name": "TimeInFuture",
        "msg": "event time beyond now + 2 s"
      },
      {
        "code": 6010,
        "name": "BadPriceProof",
        "msg": "price proof feed id, value or age check failed"
      },
      {
        "code": 6011,
        "name": "PnlMismatch",
        "msg": "Close.pnl differs from the program's computation"
      },
      {
        "code": 6012,
        "name": "QuickMismatch",
        "msg": "quick or credited amount is wrong"
      },
      {
        "code": 6013,
        "name": "FeeInvalid",
        "msg": "negative fee amount"
      },
      {
        "code": 6014,
        "name": "TightStartInvalid",
        "msg": "tight-mode start check failed"
      },
      {
        "code": 6015,
        "name": "FloorFormulaMismatch",
        "msg": "l_level does not follow the formula, or fell"
      },
      {
        "code": 6016,
        "name": "BreachInvalid",
        "msg": "breach check failed"
      },
      {
        "code": 6017,
        "name": "FailInvalid",
        "msg": "fail check failed"
      },
      {
        "code": 6018,
        "name": "QuickLimitExceeded",
        "msg": "quick profit above the limit without a fail"
      },
      {
        "code": 6019,
        "name": "PassPending",
        "msg": "journal posted while a pass is pending"
      },
      {
        "code": 6020,
        "name": "NotFlat",
        "msg": "account is not flat"
      },
      {
        "code": 6021,
        "name": "TargetNotReached",
        "msg": "balance is below the pass target"
      },
      {
        "code": 6022,
        "name": "NoPendingPass",
        "msg": "no pending pass in the required state"
      },
      {
        "code": 6023,
        "name": "PassDelayNotElapsed",
        "msg": "pass delay has not elapsed"
      },
      {
        "code": 6024,
        "name": "DailyPayoutCapReached",
        "msg": "daily payout cap reached"
      },
      {
        "code": 6025,
        "name": "PayoutNotAccepted",
        "msg": "vault did not accept the payout"
      },
      {
        "code": 6026,
        "name": "ReturnDataInvalid",
        "msg": "vault return data missing or from the wrong program"
      },
      {
        "code": 6027,
        "name": "ResetNotAllowed",
        "msg": "previous account is not locally Failed"
      },
      {
        "code": 6028,
        "name": "WrongPhase",
        "msg": "operation not valid in this phase"
      },
      {
        "code": 6029,
        "name": "MathOverflow",
        "msg": "arithmetic overflow"
      },
      {
        "code": 6030,
        "name": "CloseTooEarly",
        "msg": "account closed before 7 days in a terminal state"
      },
      {
        "code": 6031,
        "name": "RuleSetMissing",
        "msg": "rule set version not found"
      },
      {
        "code": 6032,
        "name": "BatchTooLarge",
        "msg": "more than 8 events or 3 proofs in a batch"
      },
      {
        "code": 6033,
        "name": "CancelTooEarly",
        "msg": "cancel_pass before 1 hour"
      },
      {
        "code": 6034,
        "name": "InvalidLimits",
        "msg": "pass delay outside 1 to 6 days, or zero cap or zero window"
      },
      {
        "code": 6035,
        "name": "WalletBanned",
        "msg": "wallet is banned"
      },
      {
        "code": 6036,
        "name": "EvidenceMissing",
        "msg": "evidence hash is missing or zero"
      },
      {
        "code": 6037,
        "name": "AccountHeld",
        "msg": "account is held for review"
      },
      {
        "code": 6038,
        "name": "NotHeld",
        "msg": "account is not held"
      },
      {
        "code": 6039,
        "name": "InvalidFlag",
        "msg": "a flag byte is not 0 or 1"
      },
      {
        "code": 6040,
        "name": "InvalidTokenAccount",
        "msg": "token account has the wrong owner or mint"
      },
      {
        "code": 6041,
        "name": "InvalidVaultProgram",
        "msg": "vault program account does not match the configured vault"
      },
      {
        "code": 6042,
        "name": "EngineStateMismatch",
        "msg": "stored account fields disagree with the engine state"
      },
      {
        "code": 6043,
        "name": "BadPrevHash",
        "msg": "batch.prev_hash is not the stored journal_hash"
      },
      {
        "code": 6044,
        "name": "EmptyBatch",
        "msg": "the batch has no events"
      },
      {
        "code": 6045,
        "name": "BatchMalformed",
        "msg": "the batch bytes do not decode (truncated, trailing bytes, unknown tag or enum value, bad boolean)"
      },
      {
        "code": 6046,
        "name": "ProofIndexOutOfRange",
        "msg": "an event refers to a proof index that does not exist"
      },
      {
        "code": 6047,
        "name": "ProofMissing",
        "msg": "a decisive event carries no price proof"
      },
      {
        "code": 6048,
        "name": "ProofWrongFeed",
        "msg": "proof feed id is not the market's current feed"
      },
      {
        "code": 6049,
        "name": "ProofTooOld",
        "msg": "proof is older than the market's max age"
      },
      {
        "code": 6050,
        "name": "ProofInFuture",
        "msg": "proof is more than 2 s ahead of the event"
      },
      {
        "code": 6051,
        "name": "ProofUnknownSource",
        "msg": "proof source is not supported"
      },
      {
        "code": 6052,
        "name": "ProofMockNotAllowed",
        "msg": "mock proofs are only accepted by the localnet build"
      },
      {
        "code": 6053,
        "name": "ProofBadSignedUpdate",
        "msg": "proof signed_update has the wrong shape for its source"
      },
      {
        "code": 6054,
        "name": "ProofValueInvalid",
        "msg": "proof value is not a positive price that fits"
      },
      {
        "code": 6055,
        "name": "EventPriceMismatch",
        "msg": "event price differs from the price derived from the proof and the spread"
      },
      {
        "code": 6056,
        "name": "PriceInvalid",
        "msg": "an event price is zero"
      },
      {
        "code": 6057,
        "name": "MarketDisabled",
        "msg": "market is disabled"
      },
      {
        "code": 6058,
        "name": "MarketReduceOnly",
        "msg": "market is reduce-only: opening or adding is refused"
      },
      {
        "code": 6059,
        "name": "MarketClosed",
        "msg": "market is outside its session windows"
      },
      {
        "code": 6060,
        "name": "QuantityInvalid",
        "msg": "quantity is zero, off the step or below the minimum"
      },
      {
        "code": 6061,
        "name": "TimerInvalid",
        "msg": "close timer_start is after the close time"
      },
      {
        "code": 6062,
        "name": "CreditMismatch",
        "msg": "credited amount is wrong"
      },
      {
        "code": 6063,
        "name": "TightAlreadyOn",
        "msg": "tight mode is already on"
      },
      {
        "code": 6064,
        "name": "TightNotOn",
        "msg": "tight mode is not on"
      },
      {
        "code": 6065,
        "name": "TightStartPOpen",
        "msg": "open profit is not above 1% of S"
      },
      {
        "code": 6066,
        "name": "TightStartGPeak",
        "msg": "g_peak is negative or above the open profit"
      },
      {
        "code": 6067,
        "name": "TightStartR",
        "msg": "r differs from the closed balance"
      },
      {
        "code": 6068,
        "name": "TightStartLStart",
        "msg": "l_start differs from min(static floor + 4% S, r)"
      },
      {
        "code": 6069,
        "name": "TightStartLLevel",
        "msg": "l_level differs from the tight-start formula"
      },
      {
        "code": 6070,
        "name": "FloorNotRaised",
        "msg": "g_peak is not above the stored peak"
      },
      {
        "code": 6071,
        "name": "FloorLLevel",
        "msg": "l_level differs from the ratchet formula"
      },
      {
        "code": 6072,
        "name": "TightEndNotFlat",
        "msg": "TightEnd in a batch that does not end flat"
      },
      {
        "code": 6073,
        "name": "TightNotEnded",
        "msg": "batch ends flat but tight mode is still on"
      },
      {
        "code": 6074,
        "name": "BreachLLevel",
        "msg": "breach l_level differs from the stored tight floor"
      },
      {
        "code": 6075,
        "name": "BreachBalance",
        "msg": "breach b_after differs from the closed balance"
      },
      {
        "code": 6076,
        "name": "BreachNotBelowFloor",
        "msg": "breach balance is above the tight floor"
      },
      {
        "code": 6077,
        "name": "BreachBelowStaticFloor",
        "msg": "breach balance is at or below the static floor (that is a fail)"
      },
      {
        "code": 6078,
        "name": "BreachNotFlat",
        "msg": "breach in a batch that does not end flat"
      },
      {
        "code": 6079,
        "name": "FailEventNotAllowed",
        "msg": "Fail events are only posted through report_fail"
      },
      {
        "code": 6080,
        "name": "MetaMissing",
        "msg": "the batch has no Meta event"
      },
      {
        "code": 6081,
        "name": "MetaNotLast",
        "msg": "Meta is not the last event"
      },
      {
        "code": 6082,
        "name": "MetaTwice",
        "msg": "the batch has more than one Meta event"
      },
      {
        "code": 6083,
        "name": "EngineVersionMismatch",
        "msg": "Meta engine_version differs from the program's engine"
      },
      {
        "code": 6084,
        "name": "PassAlreadyPending",
        "msg": "a pass is already requested or confirmed"
      },
      {
        "code": 6085,
        "name": "TightModeOn",
        "msg": "tight mode is on"
      },
      {
        "code": 6086,
        "name": "PhaseFailed",
        "msg": "the phase is failed (static floor or quick limit)"
      },
      {
        "code": 6087,
        "name": "RejectReasonInvalid",
        "msg": "reject reason is not 0 (NotFlat), 1 (JournalBehind), 2 (TargetNotReached) or 3 (Other)"
      },
      {
        "code": 6088,
        "name": "PayoutTallyInvalid",
        "msg": "the payout tally account does not parse"
      },
      {
        "code": 6089,
        "name": "MustReportFail",
        "msg": "the batch ends flat at or below the static floor: use report_fail"
      },
      {
        "code": 6090,
        "name": "FailReasonInvalid",
        "msg": "fail reason is not 0 (StaticFloor) or 1 (PhaseQuick)"
      },
      {
        "code": 6091,
        "name": "FailReasonMismatch",
        "msg": "the Fail event's reason differs from the argument"
      },
      {
        "code": 6092,
        "name": "FailMissing",
        "msg": "report_fail needs a Fail event"
      },
      {
        "code": 6093,
        "name": "FailTwice",
        "msg": "the batch has more than one Fail event"
      },
      {
        "code": 6094,
        "name": "FailNotBeforeMeta",
        "msg": "the Fail event is not the one right before Meta"
      },
      {
        "code": 6095,
        "name": "FailNotFlat",
        "msg": "a failing batch must end flat"
      },
      {
        "code": 6096,
        "name": "FailBalanceMismatch",
        "msg": "Fail.b_after differs from the closed balance"
      },
      {
        "code": 6097,
        "name": "FailStaticFloorNotReached",
        "msg": "closed balance is above the static floor"
      },
      {
        "code": 6098,
        "name": "FailQuickNotExceeded",
        "msg": "the quick tally is not above 0.028 S"
      },
      {
        "code": 6099,
        "name": "QuickLimitNeedsPhaseQuick",
        "msg": "the quick tally is above the limit: the fail reason must be PhaseQuick"
      },
      {
        "code": 6100,
        "name": "AlreadyHeld",
        "msg": "the account is already held"
      },
      {
        "code": 6101,
        "name": "WalletHasHeldAccount",
        "msg": "the wallet has a held account"
      },
      {
        "code": 6102,
        "name": "AccountNotTerminal",
        "msg": "the account is not in a terminal state"
      },
      {
        "code": 6103,
        "name": "InvalidVaultAccount",
        "msg": "vault account is not the owned PDA of this challenge"
      },
      {
        "code": 6104,
        "name": "ResetTierInvalid",
        "msg": "reset price: not exactly one tier has the failed account's size"
      },
      {
        "code": 6105,
        "name": "ResetPhaseOutOfRange",
        "msg": "reset price: the failed phase is beyond the reset ladder"
      },
      {
        "code": 6106,
        "name": "ResetPriceOverflow",
        "msg": "reset price: the price does not fit in a u64"
      },
      {
        "code": 6107,
        "name": "AccountAlreadyReset",
        "msg": "the previous account was already reset"
      },
      {
        "code": 6108,
        "name": "ViolationNoReset",
        "msg": "an account failed for a violation can never be reset"
      },
      {
        "code": 6109,
        "name": "MarketUnpriced",
        "msg": "the market has no half-spread in the account's rule set: an exposure-increasing fill is refused"
      },
      {
        "code": 6110,
        "name": "ReviewPending",
        "msg": "the account failed while held: both admins must release the hold or fail it for a violation first"
      }
    ],
    "vault": [
      {
        "code": 6000,
        "name": "Unauthorized",
        "msg": "sector_authority does not match the registered product's derived CPI authority"
      },
      {
        "code": 6001,
        "name": "ProductNotActive",
        "msg": "product is not active"
      },
      {
        "code": 6002,
        "name": "MissingMultisigSignature",
        "msg": "both sl8_admin and rov_admin must sign and match the configured admin pubkeys"
      },
      {
        "code": 6003,
        "name": "ProductAlreadyRegistered",
        "msg": "a product with this product_program_id is already registered"
      },
      {
        "code": 6004,
        "name": "TooManyChallengeSizes",
        "msg": "challenge_sizes exceeds MAX_CHALLENGE_SIZES"
      },
      {
        "code": 6005,
        "name": "InvalidTraderStatus",
        "msg": "trader state is not in a status that allows this action"
      },
      {
        "code": 6006,
        "name": "InvalidChallengeTier",
        "msg": "(account_size, amount) is not a challenge tier registered for this product"
      },
      {
        "code": 6007,
        "name": "WrongAmount",
        "msg": "amount does not match the required price"
      },
      {
        "code": 6008,
        "name": "PayoutCapReached",
        "msg": "payout cap for this challenge has been reached"
      },
      {
        "code": 6009,
        "name": "RequestIdMismatch",
        "msg": "proposed_request_id does not match the vault's expected next request id"
      },
      {
        "code": 6010,
        "name": "NotAbandonable",
        "msg": "challenge is not past its inactivity window"
      },
      {
        "code": 6011,
        "name": "ResetNotAllowed",
        "msg": "this record cannot be reset (not Failed, or already reset once)"
      },
      {
        "code": 6012,
        "name": "InvalidResetPhase",
        "msg": "reset_phase is outside the product's reset price table"
      },
      {
        "code": 6013,
        "name": "TooManyResetPhases",
        "msg": "reset_price_bps exceeds MAX_RESET_PHASES"
      },
      {
        "code": 6014,
        "name": "ProductAlreadyPaused",
        "msg": "product is already paused"
      },
      {
        "code": 6015,
        "name": "ZeroAmount",
        "msg": "amount must be greater than zero"
      },
      {
        "code": 6016,
        "name": "MathOverflow",
        "msg": "arithmetic overflow"
      },
      {
        "code": 6017,
        "name": "InvalidMint",
        "msg": "mint is not a valid classic-SPL Mint, or is not one of the vault's mints"
      },
      {
        "code": 6018,
        "name": "DuplicateMint",
        "msg": "usdc_mint and usdt_mint must be two different mints"
      },
      {
        "code": 6019,
        "name": "InvalidDecimals",
        "msg": "mint must have exactly 6 decimals"
      },
      {
        "code": 6020,
        "name": "WrongTokenProgram",
        "msg": "account is not owned by the classic SPL Token program"
      },
      {
        "code": 6021,
        "name": "InvalidTokenAccount",
        "msg": "token account has the wrong owner or mint for this payment"
      },
      {
        "code": 6022,
        "name": "TraderWalletMismatch",
        "msg": "trader must be the same wallet as the trader_wallet argument"
      },
      {
        "code": 6023,
        "name": "InsufficientTokenBalance",
        "msg": "trader's token account does not hold enough to pay this amount"
      },
      {
        "code": 6024,
        "name": "InvalidFeeSplit",
        "msg": "the product's fee_split_bps is above 10_000"
      },
      {
        "code": 6025,
        "name": "CycleInProgress",
        "msg": "a heartbeat cycle is already in progress"
      },
      {
        "code": 6026,
        "name": "NoCycleInProgress",
        "msg": "no heartbeat cycle is in progress"
      },
      {
        "code": 6027,
        "name": "HeartbeatTooEarly",
        "msg": "the minimum gap since the last heartbeat cycle started has not elapsed"
      },
      {
        "code": 6028,
        "name": "CycleIncomplete",
        "msg": "not every eligible claim has been processed this cycle"
      },
      {
        "code": 6029,
        "name": "ClaimNotEligible",
        "msg": "claim is not eligible for this cycle (created during it)"
      },
      {
        "code": 6030,
        "name": "ClaimAlreadySettled",
        "msg": "claim was already processed this cycle"
      },
      {
        "code": 6031,
        "name": "InvalidClaim",
        "msg": "not a valid payout claim: wrong owner, layout or address, or a malformed batch"
      },
      {
        "code": 6032,
        "name": "BatchTooLarge",
        "msg": "too many claims in one settle_claims batch"
      },
      {
        "code": 6033,
        "name": "EmptyBatch",
        "msg": "settle_claims needs at least one claim"
      },
      {
        "code": 6034,
        "name": "InvalidTally",
        "msg": "the payout_tally account is not the product's canonical payout-tally address"
      },
      {
        "code": 6035,
        "name": "BondTermInvalid",
        "msg": "not a valid bond term"
      },
      {
        "code": 6036,
        "name": "BondBelowMinimum",
        "msg": "bond principal is below the minimum"
      },
      {
        "code": 6037,
        "name": "BondWalletCapExceeded",
        "msg": "this deposit would take the wallet above its open-principal cap"
      },
      {
        "code": 6038,
        "name": "BondGlobalCapExceeded",
        "msg": "this deposit would take the vault above its global open-principal cap"
      },
      {
        "code": 6039,
        "name": "BondLocked",
        "msg": "the bond is still inside its hard lock period"
      },
      {
        "code": 6040,
        "name": "InvalidBondPosition",
        "msg": "not a valid bond position for this depositor and index"
      },
      {
        "code": 6041,
        "name": "BondIndexMismatch",
        "msg": "deposit_index does not match the wallet's next bond index"
      },
      {
        "code": 6042,
        "name": "WithdrawalExceedsReserve",
        "msg": "withdrawal exceeds what the pool's 25% reserve leaves available"
      },
      {
        "code": 6043,
        "name": "ClaimsCeilingExceeded",
        "msg": "this request would take the vault's open claims above the hard ceiling"
      },
      {
        "code": 6044,
        "name": "DuplicateChallengeSize",
        "msg": "two challenge sizes in the list have the same size; each size may appear only once"
      }
    ]
  },
  "vaultBuildProfiles": {
    "default": [
      "SL89fcsKAuWYtkEJah86WLLBxCiHd1DeNczpsDjSHDJ",
      "RovSQZxURnNgNkf7WkzRJTnhSBuN6tdfG2CQxp3rzKZ"
    ],
    "localnet": [
      "9SWJUtUBp1AyqfmAAFffbRfb4Qnr2u6Jqek8vHZMkFKP",
      "D1EuhXLMWzz9Ypy9gkkwjpzVhEXi4RoDc6NQZv9og1m6"
    ]
  }
} as const;
