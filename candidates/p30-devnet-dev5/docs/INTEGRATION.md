# Using SDK 0.1.0-dev.4

This is a source-pinned development SDK. It builds bytes and reads protocol records; it does not sign, submit, run an evaluator, determine eligibility or authenticate an RPC server. The source program IDs are not approved deployment identities.

## Read before constructing a purchase

Read and decode SectorConfig and WalletProfile, then the current RuleSet. Their fields supply rulesetVersion and nextChallengeId. For a genuinely absent first-use wallet, the source starts nextChallengeId at zero; distinguish an absent account from an RPC error or a malformed account. Concurrent purchases can make an earlier nextChallengeId stale: refresh state and rebuild after a rejected transaction.

`decodeSectorConfig`, `decodeRuleSet`, `decodeMarket`, `decodeTradingAccount`, `decodeWalletProfile` check owner, exact layout, discriminator and identity/bump. They expose raw configuration without maintaining another market/fee catalogue. Count/flag checks cover structural bounds; these functions do not reproduce contract pricing or eligibility rules. Reserved bytes are retained, not required to be zero. Market session entries remain raw configuration rather than an SDK trading decision.

`decodeVaultState` additionally takes an explicit vault build profile. Both source admin-key pairs are public configuration. Default and localnet-feature binaries have different VaultState addresses even if run on the same validator. The application must choose the profile from verified build evidence; the SDK does not infer it from a cluster name.

## Purchase or reset

Both Rust PurchaseAccounts and TypeScript PurchaseAccounts require trader, next challenge ID, current ruleset version, vault build profile, mint, trader token account, vault SL8 destination and lev fee destination. The builders derive all program PDAs and the payout pool. Token accounts need not be ATAs; the contracts verify their owners/mints. Fetch and verify these payment destinations before asking the user to approve spending. The SDK does not create token accounts or calculate prices/fees.

The account-creation payer is always the trader, as both handlers require. A separate transaction fee payer is supported by the general compiler but does not change that contract requirement. Reset also needs the previous challenge ID; it creates a new challenge rather than overwriting the failed challenge.

```ts
import {
  buildOpenAccountPlan, compileUnsignedTransaction,
  type DevelopmentConfig, type PurchaseAccounts,
} from "@setl8/sdk";

export function preparePurchase(
  config: DevelopmentConfig,
  accounts: PurchaseAccounts,
  tierIndex: number,
  recentBlockhash: string,
) {
  const plan = buildOpenAccountPlan(config, accounts, tierIndex);
  return compileUnsignedTransaction(config, {
    feePayer: accounts.trader,
    recentBlockhash,
    instructions: plan.instructions.slice(1),
    computeUnitLimit: plan.computeUnitLimit,
    format: "legacy",
  });
}
```

The plan already contains SetComputeUnitLimit(400000). The compiler owns budget instruction creation, so pass the application instruction slice plus the plan's limit. Passing duplicate/existing budget instructions is rejected. Reset uses buildResetAccountPlan with the same pattern. Raw buildOpenAccount/buildResetAccount are also available for applications with their own transaction assembler; those callers must include the documented budget themselves.

The result contains message bytes, transaction bytes with zero-filled signature slots, required signer public keys and measured packet size. These bytes are unsigned and cannot be submitted as a valid signed transaction. Obtain fresh blockhash/validity metadata externally and route signing/submission through the application's authorized workflow. Recompile if instructions, payer, lookup data, priority fee or format changes.

## Consume evaluator batches

Rust exports the unchanged canonical crate under setl8_sdk::journal: JournalBatch, JournalEvent, PriceProof, numeric enums, encoders/decoders and injected/native hash helpers. It remains the same implementation used upstream. TypeScript exports corresponding wire codecs and asynchronous SHA-256 genesis/proof/chain-step helpers. Quantized proof values use signed i128 in Rust and bigint in TypeScript; nanosecond timestamps and sequence numbers must never pass through JavaScript Number. Explicit decimal strings are needed when designing application JSON transport; no generic lossless JSON parser is implied by these APIs.

Map the evaluator's Batch into EvaluatorBatchInput without changing its decisions:

| Evaluator output | SDK input |
| --- | --- |
| batch.to_bytes() | batch_bytes / batchBytes |
| kind | PostJournal or ReportFail(reason) |
| markets | strictly ascending market IDs, including floating-proof markets |
| cu_limit | Rust u64 / TypeScript bigint cuLimit |
| tx_format | Legacy or V0Lookup |

Provide JournalInstructionAccounts with evaluator, trader, challenge ID and the challenge's stored ruleset version. build_evaluator_batch_plan/buildEvaluatorBatchPlan creates the canonical outer Vec<u8> instruction argument, ordered fixed accounts, read-only remaining Market PDAs and explicit budget. It checks wire validity, metadata ranges/order and presence of event markets. It cannot infer all floating-proof markets from feed IDs and does not rerun the evaluator or contract business checks. In particular, a structurally valid report_fail plan is not evidence of a valid failure decision.

TypeScript compileEvaluatorBatch compiles the plan with evaluator as fee payer, preserves the requested format and remeasures actual transaction size. It requires the caller's recent blockhash and, for V0Lookup, lookup table snapshots. An oversized legacy plan fails; the SDK does not silently switch formats or split a batch. Optional priority fees are u64 bigint and count toward size. Compare with evaluator tx_bytes only under identical fee-payer, priority-fee and lookup assumptions; the SDK deliberately measures its own full packet instead of trusting an estimate.

Rust now compiles unsigned messages through `setl8_sdk::transaction::compile_unsigned_transaction` and `compile_evaluator_batch`. See BINDINGS.md for the native input/result types and cross-language message-ordering distinction. The backend maps the evaluator's exported fields into EvaluatorBatchInput; no evaluator runtime dependency is bundled.

## Decode outcomes correctly

decodeLevEventCpi / decode_lev_event_cpi takes the actual emitting program and full inner-instruction bytes. It dispatches all 24 source lev event types. EventLog exposes exact eventBytes/proofBytes; decode those with journal codecs when needed. An envelope decode is not proof validation, a chain replay or authenticated recording. Filter failed transactions and obtain emitter identity from trusted transaction metadata.

Opened and AccountReset describe purchase/reset outcomes. PassFinalized means a vault payout claim was queued; it does not mean stablecoins arrived. The keeper's heartbeat can settle claims partially. Preserve that distinction in frontend/backend status.

decodeProgramError / decode_program_error needs the actual failing program ID. Code 6000 has different meanings in lev and vault; a top-level lev call can fail inside a vault CPI. Unknown programs/codes return null/None, including framework/runtime errors absent from the source custom-error lists. Do not guess the emitter from an error number alone.

## Lookup trust and remaining integration

Lookup snapshots include address, owner, raw account data and observation slot. The compiler verifies the lookup-program owner, bounded layout, active status and that observation occurred after the extension slot. It does not fetch data, verify RPC identity, prove that data is fresh at submission, or independently authorize loaded accounts. The signer must perform its own policy inspection using independently obtained table contents.

The tests cover local compilation and browser-target execution, not live wallet prompts, network retries, validator execution, deployed binary identity or settlement. See BINDINGS.md for all 43 typed bindings and source-defined vault account readers, STATUS.md for current coverage, and COMPATIBILITY.md for final handover requirements.
