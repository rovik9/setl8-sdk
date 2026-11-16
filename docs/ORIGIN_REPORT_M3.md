# Setl8 SDK handoff — milestone 3

Date: 2026-10-24. Workspace: `/Users/rovik/Documents/setl8-sdk`. SDK **0.1.0-dev.3**; interface **setl8-sdk-dev-v1**. Compatibility remains **development-source-only**, with deployment_verified=false. This increment preserves milestones 1/2 and adds purchase/reset, complete lev state/event reading, program-scoped errors, canonical journals and unsigned transaction construction.

## Exact source baseline

| Repository | Accepted HEAD |
| --- | --- |
| setl8-lev-trading | `2c70883ac805f02844530cab5989a98f769ef73e` |
| setl8-vault | `4ca958c7b958a3de2e07cc9060cf3a4a93060396` |
| setl8-shared-interfaces | `3b0580c47979387e03f11c280d93a5870c66cd3e` — version 0.5.0 |

These revisions and inspected source-file hashes passed the upstream-drift check. Lev remains on main, 18 commits ahead of origin/main, with its six pre-existing untracked .DS_Store files; vault/shared remain clean. No contract directory was edited, formatted, built or used as an output directory. All compilation/tests run inside this SDK or its extracted copy.

Accepted IDL SHA-256 values remain:

- Lev: `f11690ed39dd083e3a90116c71f8b102877529f1b97dfe82c5d03b560fbfbba8`.
- Vault: `27c7f430553713d96b3e96333e562a2691615f769781bfdf5311b189d782b111`.

The selected paths are checked against actual source declarations and handlers. Full IDL generation/binary provenance is still unverified; these are not deployed interfaces.

## Implemented and working

1. **All six trader instruction builders.** New open_account/reset_account builders and 400,000-CU plans join cancel_pass, request_advance, release_account and close_account. Purchase/reset derive all program PDAs, preserve 20/22 ordered account metas and exact arguments, and force the account-creation payer to equal the trader. The caller supplies token accounts/mint and refreshed next challenge/ruleset values. Pricing, token-owner checks and eligibility remain on chain.
2. **All five lev state types.** New SectorConfig (270 bytes), RuleSet (552), Market (128) plus existing TradingAccount (207) and WalletProfile (56). Types/readers are generated from IDL after comparing complete source field order/types. Owner, discriminator, exact length, PDA identity/bump and relevant structural flags/counts are checked. Fixed numeric arrays and nested Session records preserve exact values. VaultState (290 bytes) is also decoded with an explicit vault build profile.
3. **All 24 lev CPI events.** A typed dispatcher supports admin, market, wallet, purchase/reset, pass, hold/fail and EventLog events. The complete Anchor inner-instruction prefix and emitting program are checked. EventLog byte vectors are preserved exactly and decoded separately using journal codecs; their presence does not establish proof validity or recording authenticity.
4. **All custom error codes.** 111 lev and 45 vault names/messages are source/IDL compared and decoded by actual failing program ID. Unknown programs/codes remain unknown. Framework/runtime errors are not mislabeled as custom program errors.
5. **Canonical journal integration.** The complete journal-types 0.1.0 Cargo manifest, source and tests are vendored byte-for-byte from the accepted lev revision. Rust re-exports that crate; it is not rewritten. TypeScript gets source-generated event variants and independently implemented checked event/proof/batch codecs. All nine event variants, bounded 8-event/3-proof batches, 512-byte signed updates, unknown tags/enums, booleans, signed i128 proof values and lossless u64/i64 are covered. Genesis, proof and next-chain-step hashes match original vectors.
6. **Evaluator journal plans.** Both languages construct post_journal/report_fail instructions, including the outer Borsh Vec<u8>, optional fail reason, correct evaluator authority, ordered fixed accounts, read-only remaining market PDAs and explicit compute budget. Input retains supplied evaluator cu_limit/tx_format; the SDK does not derive a competing compute model, split batches or recreate trading rules.
7. **Unsigned TypeScript messages.** Explicit legacy/v0 compilation, payer/blockhash input, u64 bigint priority fee, lookup snapshot decoding, required signer extraction and actual packet-size measurement. The 1,232-byte ceiling includes every signature slot and both compute instructions when present. Duplicate budgets, unsupported formats, invalid lookup owners/layouts, inactive/unmatured tables and oversize packets fail. Evaluator convenience compilation preserves its format and uses evaluator as payer. No key, signature, RPC request or transaction submission is involved.

Coverage is now **8/25 lev instructions**, **0/18 direct vault instructions**, **5/5 lev account types**, **1/6 source vault account types**, **24/24 lev events**, and **156/156 listed custom errors**. Sector CPI use inside lev is not counted as a direct vault builder.

## Public interfaces other repos can use

Existing order/lifecycle APIs remain available. New interfaces:

| Concern | Rust | TypeScript |
| --- | --- | --- |
| Purchase/reset | PurchaseAccounts; build_open_account, build_reset_account; corresponding _plan functions | PurchaseAccounts; buildOpenAccount, buildResetAccount; corresponding Plan functions |
| New PDA helpers | derive_ruleset, derive_market, derive_vault_state, derive_vault_pool; VaultBuildProfile | deriveRuleSet, deriveMarket, deriveVaultState, deriveVaultPool; VaultBuildProfile |
| State | decode_sector_config, decode_ruleset, decode_market, decode_vault_state | decodeSectorConfig, decodeRuleSet, decodeMarket, decodeVaultState |
| Events/errors | decode_lev_event_cpi, LevEvent; decode_program_error, ProgramErrorInfo | decodeLevEventCpi, LevEvent; decodeProgramError, ProgramErrorInfo |
| Journals | setl8_sdk::journal, including canonical JournalBatch/JournalEvent/PriceProof and hash functions | encode/decodeJournalEvent, encode/decodePriceProof, encode/decodeJournalBatch; journalGenesisHash, journalProofDigest, journalNextHash |
| Evaluator plans | JournalInstructionAccounts, EvaluatorBatchInput, build_evaluator_batch_plan, EvaluatorBatchPlan | JournalInstructionAccounts, EvaluatorBatchInput, buildEvaluatorBatchPlan, compileEvaluatorBatch |
| Messages/lookups | Unsigned instruction plans; compiled message support remains pending | compileUnsignedTransaction, decodeLookupTable; UnsignedTransactionInput/Result, LookupTableInput |

DevelopmentConfig is unchanged. New account/event decoders use DecodeError; prior AccountDecodeError/SdkError APIs remain intact. The integration guide includes a purchase example and an exact evaluator-output mapping.

## Validation results

- **104 Rust tests:** 24 SDK tests, including the original seven order codec tests, plus all 80 tests from the unchanged canonical journal crate. Upstream journal tests include original vectors, proof checks, hash-chain tampering, bounded decoding and property tests. This is not a claim of replaying the entire evaluator/verifier suite.
- **34 TypeScript test groups:** original signing cases, all state/event fields, malformed/truncated/trailing inputs, owned decoded buffers, custom errors, purchase ranges, i128 boundaries, hash vectors, unsigned purchase/reset and journal message assembly, lookup validation and packet boundaries.
- **577 original order parity cases:** unchanged input SHA-256 `504dc802830794e5578dadbf68d4d5779b36c12361cc6ea35ecbf506c2114d5c`, including all 17 original signed orders from 11 source scenarios.
- **70 existing lifecycle cases:** 280 independent account/event records, 210 instructions, 490 PDA comparisons and 70 release plans.
- **24 extended cases:** 672 source-packed records (96 accounts and 576 event envelopes), 96 additional PDA comparisons, 48 purchase/reset instructions and budget plans, 144 evaluator journal plans. Rust and TS also match independently derived expected accounts and source-checked IDL metadata.
- **2,435 journal cases:** original bytes and hashes, generated boundaries including i128 extremes, every truncation of the original records, trailing data and unknown event tags. Both languages agree on acceptance, all typed values, exact re-encoding and original hashes.
- **Browser smoke:** 72-module browser-target bundle executed without Node process/Buffer globals; purchase compilation, state/event decoding, journal i128/hash and evaluator plans work. Fixtures, manifests, source snapshots and operational files are excluded from that bundle. Actual wallet/browser-extension integration remains untested.
- SDK formatting, warnings-denied clippy, all generation/provenance checks and upstream drift checks pass. All 30 previously accepted immutable files are byte-identical to the milestone 2 archive; the new canonical crate and all new source snapshots also match their pinned upstream hashes.
- Two source archives were byte-identical. The complete gate also passed from a clean extracted archive after an offline locked npm install, using only SDK sources and the local dependency/tool cache. The package dry-run contains 55 dist/metadata entries and no fixtures or operational files. The delivered release-manifest.json and SHA256SUMS identify the final artifact. No build depends on absolute contract-folder paths. The source archive is not a published registry package or a guarantee of cross-platform bit-identical binaries.

Synthetic fixtures are explicitly labeled SDK-generated. They are not represented as upstream-produced vectors, live chain captures or successful contract execution. A test fixture can be structurally valid while intentionally violating a business rule.

## Decisions affecting other workstreams

- **Frontend:** read current state and token destinations before constructing purchase/reset; use bigint for all 64/128-bit values. The trader funds account-creation rent. The SDK does not quote/reset prices or create token accounts.
- **Backend:** provide unchanged evaluator batch bytes, kind/reason, ascending market list, cu_limit and tx_format. The planner requires every event market but cannot independently infer floating-proof feed-to-market dependencies. TypeScript measures the final packet after priority fees and actual lookup resolution; no auto format fallback is applied.
- **Signer:** account/error/event decoding and message construction are primitives, not authorization. Independently verify the complete message and lookup table contents. A passing SDK decoder does not attest RPC data or establish deployed-code identity.
- **Verifier:** canonical journal definitions/hash primitives may be shared; independent recording and business replay remain outside this SDK. EventLog is an envelope, not a proof that its inner data is economically valid.
- **Vault/build identity:** default and localnet-feature builds use different compiled admin keys in VaultState seeds. Explicit VaultBuildProfile is required even on a local validator. No private key file was read.
- **Compute:** source handover rule 3 prescribes 400,000 for open/reset/release plans. Journal limits come from the evaluator, never from that lifecycle constant or an old 200,000 default.
- **Payout UI:** Paid/PassFinalized means queued/accepted; keeper settlement and partial payments must be tracked separately.

## Remaining work and requirements for Claude

1. Implement the remaining 17 lev instructions in bounded groups: permissionless finalize_pass, remaining evaluator lifecycle methods, then admin bindings with handler-required signer flags. IDL admin flags alone are insufficient; see lev instructions/admin_action.rs and set_paused.rs.
2. Finish direct vault bindings and state. Available IDL lacks source PayoutClaim (`state/payout_claim.rs`), BondPosition (`state/bond_position.rs`) and BondCapTracker (`state/bond_cap_tracker.rs`). Request verified complete account exports/layouts and vectors, or perform a separately reviewed source-codec implementation. ProductRegistry/TraderState have IDL definitions but are not yet decoded here. No claim that these exports block the eight completed lev builders.
3. Agree on immutable evaluator crate distribution for a directly typed Rust evaluator::Batch adapter. Current integration uses a narrow, explicit transport of already-exported fields from `crates/evaluator/src/types.rs`; no evaluator runtime or engine copy is introduced. Journal distribution is locally solved by the unchanged, hashed vendored crate, but owner-approved registry/release distribution remains a later decision.
4. Add native Rust legacy/v0 message assembly and richer source-produced batch/ALT fixtures. Current full-message assembly is TypeScript; Rust stops at instruction plans. Fixed lifecycle budgets are documented in `handover/backend-compute-contract.md`; an exported lookup would remove this document-level dependency.
5. Final handover must include source commits, feature flags/admin build profile, final IDs/genesis identity, reproducible IDL recipe, binary hashes and deployed-code attestation. Lev's current ID remains a source placeholder. Actual network/wallet/validator/settlement integration has not run.
6. Establish CI and reviewed registry package releases after the user authorizes remote/publication work. Keep private=true/publish=false meanwhile. No production readiness claim is made.

## Changed files and Git state

Compared with the preserved milestone 2 source archive: **69 new files and 16 modified files**, no deleted files (excluding generated graph/scratch/build output). Thirty new immutable evidence files comprise 13 selected upstream snapshots and 17 canonical journal crate files; extended/journal synthetic fixtures are separate.

- Rust: new wire, state, purchase, extended-generated, journal-instructions and generated-discriminator modules; extended tests; three new example/support paths for parity; complete unchanged vendor/journal-types. lib.rs and crate/workspace manifests/lock updated.
- TypeScript: new state/purchase/wire/transaction/journal modules and generated bindings; extended/journal/transaction tests and parity runners; index.ts and package version updated.
- Evidence/tooling: extended source/schema/vector/parity tools; canonical journal capture/generation/vector/parity and instruction evidence tools; expanded browser smoke; lifecycle version consistency check now compares to the current manifest without changing the original milestone 2 capture version.
- Compatibility/docs: manifest/inventory, README, STATUS, COMPATIBILITY, new INTEGRATION guide and this report; graph ignore excludes immutable vendor sources, AST graph refreshed.
- npm package versions/lock changed but dependency graph is unchanged. Cargo adds the local journal crate and **25 locked registry dependencies for its upstream test suite**; no previously locked registry package version was changed.

The SDK is still a new repository on main with **no commits and no remote**. All source remains uncommitted/untracked for review; git diff alone is not a complete view of this work. Existing milestone archives remain available in ignored work/. Local Git identity remains Rovik <therovikdev@gmail.com>. No remote, commit, push, publish, deployment, wallet signature or transaction submission was performed.
