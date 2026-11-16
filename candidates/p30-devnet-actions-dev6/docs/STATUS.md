# Experimental P30 action/history candidate status

This workspace is **0.1.0-dev.6**, profile `p30-devnet-actions-2026-11-02-v1`, awaiting Origin review. The new source manifest is `compatibility/p30-actions-candidate.json`. It adds 13 bounded unsigned actions, exact claim/tally/BTC readers, queue-event correlation, settlement outcomes and lossless history transport. See `docs/P30_ACTIONS_USAGE.md`. Accepted dev.4/dev.5 remain unchanged. Runtime imports, consumer repins, actual signing/submission and live app execution are outside this candidate.

Archived genuine A1 history confirms an already completed 200 test-USDC transfer; this is distinct from synthetic fixture checks and new app execution. Full verification counts and local archive hashes are reported separately after the gate. Initial operational consumer allowlist remains post_journal only.

## Historical dev.5 candidate status

This isolated workspace is **0.1.0-dev.5**, experimental profile `p30-devnet-2026-10-31-v1`, awaiting Origin review. It adds unsigned purchases, checked account reads and Opened correlation under a distinct context. Candidate provenance is in `compatibility/p30-candidate.json`; usage and admission responsibilities are in `docs/P30_DEVNET_USAGE.md`. No consumer/runtime release is accepted or repinned. The historical compatibility manifest and all old fixtures/vendor remain unchanged.

## Historical accepted status through milestone 4

Current SDK: **0.1.0-dev.4**, interface **setl8-sdk-dev-v1**, development-source-only. The accepted protocol commits are unchanged. All source-defined instruction/state surfaces in the requested lev/vault scope now have bindings. Final deployed compatibility remains unverified.

## Current completed scope

- All **25 lev + 18 vault instructions**: typed explicit-account builders, exact argument codecs and program-scoped decoders. Complete source account-declaration checks, nested type checks, fixed Token/System IDs, handler-dependent admin signer flags, and remaining-account shape checks. Specialized derived-account helpers additionally cover trader/journal/finalization/settlement paths.
- All **5 lev + 6 vault Anchor account types**, including source-defined PayoutClaim/BondPosition/BondCapTracker omitted from the cached vault IDL. ProductRegistry's fixed 621-byte allocation and variable serialization/padding are handled. Shared payout tally and return outcomes, PDA/ATA derivation, all 24 lev CPI events and 156 custom errors are covered.
- Both Rust and TypeScript compile unsigned legacy/v0 messages with explicit budgets/priority fees, caller-supplied lookup snapshots, signer extraction and actual full-packet size limits. Rust uses pinned official Solana message/lookup implementations. Full canonical message bytes are not universally identical between the official compilers; resolved semantics and sizes are checked.
- Canonical order/journal implementations and all prior fixtures are preserved. New feed-id hashing matches the original vectors. No engine/evaluator policy, recorder, keeper service, signing or submission is implemented.
- Checks: **115 Rust tests, 43 TypeScript groups**; existing parity suites plus **516 cases across all 43 instructions, 108 vault records, 344 compiled-message comparisons**. Browser smoke covers full admin/vault bindings and finalization as well as prior flows. Local CI checks locks, artifacts and deterministic source packaging; a pinned Linux/macOS workflow is configured, not remotely executed.

## External work before deployment/consumer release

1. Claude's final source/features/IDs/genesis and binary/IDL provenance; independently checked deployed code; actual wallet, validator, RPC and settlement integration. These cannot be certified by source-level library tests.
2. The backend must supply canonical evaluator batch output through the exported EvaluatorBatchInput boundary. A directly typed dependency on the unpublished evaluator crate is an optional future distribution decision; the SDK already consumes its exact batch bytes/markets/cu_limit/tx_format without reproducing decisions.
3. Run the configured CI on the eventual remote, review Cargo/npm distribution/licensing/package policy, and authorize commits/remote/publication separately. The SDK is still private, uncommitted and has no remote. Reproducible source archives are the current distribution artifact.

No source-defined binding remains inventoried-only. Incomplete vault IDL coverage has been resolved locally using checked source layouts and independent synthetic records; final upstream exported vectors/artifact provenance remain desirable handover evidence, not unimplemented SDK readers.

## Historical milestone 3 baseline (superseded)

Current SDK: **0.1.0-dev.3**, interface **setl8-sdk-dev-v1**, development-source-only. Source revisions remain lev `2c70883ac805f02844530cab5989a98f769ef73e`, vault `4ca958c7b958a3de2e07cc9060cf3a4a93060396`, shared `3b0580c47979387e03f11c280d93a5870c66cd3e` (0.5.0). All work is local and uncommitted. No deployment or live integration is verified.

## Current coverage

- Eight of 43 inventoried instructions: all six trader lev methods, plus post_journal/report_fail. Purchase/reset plans and release plans include the documented 400,000-unit budget. Journal plans preserve explicitly supplied evaluator cu_limit and tx_format.
- All five lev account types; VaultState with an explicit default/localnet build profile; all 24 lev event-CPI variants, including opaque EventLog event/proof byte vectors; all 111 lev + 45 vault custom errors scoped by actual failing program.
- Canonical journal-types 0.1.0 source, manifest and tests vendored unchanged. Rust re-exports the canonical crate. TypeScript event types generated from its Rust definitions; checked event/proof/batch encoding/decoding including i128, and genesis/proof/chain-step hashes.
- TypeScript unsigned legacy/v0 compilation, exact u64 priority fees, explicit budget/format, lookup ownership/shape/activation checks, and final 1,232-byte limit including all signatures and compute instructions. No automatic fallback or lookup fetching. Rust exports instruction plans, not a compiled-message serializer.
- Full gate: 104 Rust tests, 34 TypeScript groups; 577 order cases; 70 lifecycle cases; 24 extended cases (672 records, 96 new PDA comparisons, 48 purchase/reset plans and 144 evaluator plans); 2,435 journal valid/malformed cases. Browser smoke covers purchase compilation, i128 journal proof, hashing and evaluator plans without Node globals. See ORIGIN_REPORT_M3.md for packaging verification.

## Next work, in order

1. Permissionless finalize_pass and evaluator confirm/reject/hold/activity bindings, then source-verified admin authority handling. Eight lev instructions are implemented; 17 lev and 18 vault remain inventoried.
2. Remaining vault state and instruction families: source-verified ProductRegistry/TraderState plus explicit layouts/vectors for PayoutClaim, BondPosition and BondCapTracker omitted from the IDL. Preserve queued-versus-settled payout semantics.
3. Direct adapter to the evaluator's Rust Batch type through an agreed immutable crate distribution; native Rust legacy/v0 message assembly; broader source-emitted batch/lookup fixtures; real wallet/validator/RPC integration only when separately authorized.
4. Complete upstream IDL/binary provenance and deployment/build-profile attestation, then CI and reviewed Cargo/npm publication packaging. Source archives already contain everything needed for local locked checks.

No upstream change blocks the completed paths. Production compatibility is blocked by final deployment/build evidence; incomplete vault exports and unresolved evaluator distribution constrain the remaining work. Structural decoders, unsigned builders and lookup checks do not establish trust in an RPC provider, verify trading eligibility or replace signer/verifier policy.

## Historical milestone 2 baseline (superseded by the status above)

SDK: **0.1.0-dev.2**, interface **setl8-sdk-dev-v1**. Source-only development compatibility; no chain integration or deployment verified. Milestone 1 is preserved in docs/ORIGIN_REPORT.md and an ignored source archive under work/milestone1-baseline. Source revisions and the upstream protocol profile are unchanged. See compatibility/manifest.json for exact revisions, hashes and initial repository state.

## Implemented

- Standalone Rust workspace and ESM TypeScript/browser package, exact direct dependencies, dependency lockfiles, pinned Rust/Node/npm tool versions, checked configuration and deterministic source archives.
- Inventory of all **25 lev + 18 vault instructions**, with argument definitions, account order/declared privileges, authority categories, IDL account/event/error/type inventory, additional source account definitions, and staged coverage status.
- Rust and TypeScript canonical 48-byte OrderIntent encoding/decoding and 93-byte signing-message construction. All six kinds; u64/i64 exactness, explicit nonce/enum/side/length/range checks, and decimal-string TypeScript transport. Rust delegates to a byte-identical, provenance-pinned upstream codec snapshot.
- Development configuration validation; TradingAccount and event-authority PDA helpers; unsigned cancel_pass builder; full inner-instruction PassCancelled event decoder from milestone 1.
- Source/IDL-generated TradingAccount (207-byte) and WalletProfile (56-byte) types/readers, with program owner, exact discriminator/length, canonical PDA/bump, flag and status/pass-state checks. Legitimate violation pass state 3 is preserved, and 64-bit values are exact. Byte arrays own their storage even for Node Buffer input.
- Unsigned request_advance, release_account and close_account builders; wallet/config/sector-authority/product-registry/vault-trader-state PDA helpers. Release plans include the documented 400,000-unit budget before the activity instruction; fee payer/blockhash/signatures remain caller work.
- Full PassRequested and AccountAbandoned event-CPI decoders. New bindings delegate eligibility to current contracts and do not duplicate lifecycle/trading decisions.
- Immutable original 11 evaluator scenarios and extracted 17 signed order cases, source/IDL checks, Rust and TypeScript signature checks, cross-language parity with independent Python byte packing, browser-only bundle smoke, upstream drift detection and generated-definition drift checks.

## Validation

- Rust: **18 tests** (7 unchanged upstream codec tests + 6 original SDK protocol tests + 5 lifecycle groups).
- TypeScript: **16 test groups**, including all 17 original signatures/tamper checks, numeric/enum/length failures, account identity/flags/states, owned array storage, source-checked instruction flags, events, configuration and unsigned legacy release-plan assembly with same or separate fee payer.
- Parity: **577 cases** = 17 original orders + 48 signed/unsigned boundaries across all kinds/sides + 512 seeded cases. Both languages match independently packed order/message bytes and each other's instruction data, ordered account flags, PDA addresses/bumps and decoded event values.
- Additional lifecycle parity: **70 synthetic cases**, 280 independently packed account/event records, 210 instruction comparisons, 490 PDA comparisons and 70 release budget plans. These fixtures are clearly marked SDK-generated, not upstream/chain captures. Their independent packing is reproducible and checked, and all account/event fields are compared losslessly.
- Browser-target bundle and isolated-runtime smoke: no Node process/Buffer globals; exact bigint/JSON transport, orders, signing bytes, PDA/instruction construction and inner-instruction event decode; no fixtures, compatibility files or operational files bundled. Real wallet integration remains untested.
- Snapshot/source hashes, generated definitions, Rust formatting and clippy are part of `npm run check`. Source archives are checked for deterministic output and self-contained execution separately.
- The complete gate passed in the working SDK and in a clean extracted source archive after an offline locked npm install. Repeated source archives were byte-identical. The npm package dry-run contains dist files and package metadata only; nothing was published.
- The upstream-drift check caught lev advancing during implementation. Three documentation-only commits were reviewed and recorded, moving the accepted revision from d44feab6806cf89f4a1ce5005d6399553c65ec78 to 2c70883ac805f02844530cab5989a98f769ef73e. Code, IDLs and vectors are unchanged; proposed news behavior remains unimplemented.
- Contract source trees have not been built, formatted, edited, committed, deployed or pushed. Tests run only in this SDK. Source signatures are existing fixture data; no real or disposable wallet keys need to be generated.

## Next bounded work

1. Complete purchase/reset builders, RuleSet/Market/SectorConfig and relevant vault state, further events and error decoding. The existing challenge read/advance/activity/closure paths are implemented; verify each next path against source and resolve complete exports/codecs for the vault's three omitted IDL account types.
2. Reuse pinned journal-types/evaluator exports for journal/proof codecs and batch inputs. Implement unsigned journal transactions consuming Batch.cu_limit and tx_format, strict size checks including budget/priority fee instructions, legacy/version-0 lookup support, and remaining market account ordering. Do not recreate trading rules or signer authorization.
3. Add evaluator/admin/permissionless bindings in reviewed slices. Lev dynamic admin authority is stricter than IDL-declared signer flags; apply the handler requirements explicitly. Keep keeper operation, signatures, evaluator runtime and verifier recording outside the SDK.
4. Complete account/event/error coverage and adversarial corpus; verify final IDL/binary provenance and cluster deployment handover; add reproducible registry package layout and CI/consumer release gates before any authorized publication.

## Blockers and limits

No upstream export blocks milestones 1 or 2. Subsequent coverage needs source-verified codecs or complete exports for PayoutClaim/BondPosition/BondCapTracker, verified final artifact generation, deployment identities/binary hashes, and a distribution decision for canonical Rust crates. The fixed lifecycle compute limit is currently documented in backend-compute-contract.md rather than exported as a lookup API; this SDK pins/checks that document and does not substitute it for the evaluator's journal compute model. Details and source evidence are in docs/COMPATIBILITY.md.

No remote, commit, package publication, deployment, transaction submission, or changes to source repositories were made. Git identity is configured locally as Rovik <therovikdev@gmail.com>. SDK work remains an uncommitted new repository for review.
