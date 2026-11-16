# Setl8 SDK completion report for the accepted development sources

Date: 2026-10-24. Workspace: `/Users/rovik/Documents/setl8-sdk`. SDK **0.1.0-dev.4**; protocol profile **setl8-sdk-dev-v1**. This increment completes source-defined instruction/state binding coverage and native Rust unsigned message support. Deployment compatibility, live application integration and publication remain separate external gates.

## Exact revisions and identities

| Source | Accepted revision | Interface version |
| --- | --- | --- |
| setl8-lev-trading | `2c70883ac805f02844530cab5989a98f769ef73e` | program/evaluator 0.1.0 |
| setl8-vault | `4ca958c7b958a3de2e07cc9060cf3a4a93060396` | program 0.1.0 |
| setl8-shared-interfaces | `3b0580c47979387e03f11c280d93a5870c66cd3e` | 0.5.0 |

Declared source IDs are lev `9NAdnJ7ySQqPYuPKu6d6wCbcaHHMnzwFT6xEcRfXX2a7` and vault `2Z6WNsj4hNhKhmK9Cj3sXV5San9VYhh8gwtyvBfpP6ft`. The lev source ID is a placeholder; neither ID is attested here as deployed. Configuration remains explicit localnet/genesis/profile input with deployment_verified=false.

IDL hashes remain lev `f11690ed39dd083e3a90116c71f8b102877529f1b97dfe82c5d03b560fbfbba8` and vault `27c7f430553713d96b3e96333e562a2691615f769781bfdf5311b189d782b111`. All relevant source declarations are checked, but no contract generator or binary build ran, so IDL generation/binary provenance is not certified.

## Completed source binding coverage

| Surface | Coverage and qualification |
| --- | --- |
| Lev instructions | **25/25** typed explicit-account builders and argument decoders |
| Vault instructions | **18/18** typed explicit-account builders and argument decoders; five are sector CPI interfaces |
| Lev accounts | **5/5** Anchor account types, plus the shared raw payout tally |
| Vault accounts | **6/6** source-defined types, including the three omitted IDL entries |
| Lev CPI events | **24/24**, including EventLog raw journal/proof bytes |
| Custom errors | **111 lev + 45 vault**, scoped to the actual failing program |
| Unsigned messages | Legacy and version-0 in **Rust and TypeScript**, with budgets, priority fees, lookup resolution and full packet size checks |
| Canonical formats | Existing order/signing payload, journal event/proof/batch, genesis/proof/chain-step/feed-id hashing preserved and checked |

Typed explicit-account builders require callers to supply named public keys. They encode arguments, preserve source account order/privileges and apply known signer requirements. They do not claim to derive every application account automatically or establish eligibility. Specialized derived-account/budget helpers are also provided for trader flows, evaluator journals, permissionless finalization and vault claim settlement.

The inventory no longer has inventoried-only instruction entries. Every method has executable construction and decoding checks, rather than metadata-only scaffolding.

## Newly implemented in this increment

1. **Remaining 35 instruction bindings.** Generated Rust/TypeScript argument and account types cover all source methods, including nested market/ruleset arguments, challenge tiers, bond terms and pool enums. All 43 methods are compared with complete source account declarations, argument signatures and referenced type definitions. Existing convenience APIs remain compatible.
2. **Admin signing requirements.** Lev UncheckedAccount IDL flags are supplemented from handlers. create_market/update_market and pausing allow either admin; unpausing and the other paired-admin methods require both. An explicit AdminApproval/BindingOptions mode controls the correct flags, and insufficient modes fail locally. Vault declared admin signers remain intact. On-chain key checks are still authoritative.
3. **Remaining account groups.** Journal remaining accounts are at most eight read-only nonsigners. settle_claims takes one to six writable nonsigner triples. Other bindings reject extra accounts. Fixed classic Token/System program addresses are checked. The settlement helper derives canonical USDC/USDT ATAs and rejects duplicate claim addresses.
4. **Five remaining vault readers.** ProductRegistry, TraderState, PayoutClaim, BondPosition and BondCapTracker join VaultState. The three omitted IDL account layouts are read from complete checked source declarations, not inferred from missing IDL fields. Owner/discriminator/allocation/PDA/bump, flags/enums and bounded counts are checked.
5. **Variable registry allocation.** ProductRegistry is a fixed 621-byte allocation containing variable-length Borsh vectors. The decoder accepts arbitrary unused allocation padding, including nonzero stale bytes. Other sizes are TraderState 115, VaultState 290, PayoutClaim 138, BondPosition 100 and BondCapTracker 57 bytes.
6. **Claim/bond/shared helpers.** General product/trader PDAs, payout claims, bond positions/caps/claims, payout tally and classic associated token addresses are derived. PayoutClaim kinds 0/1 use different canonical seeds. Tally decoding accepts source-authorized appended sector data. Exact one-byte activity/payout return values preserve Paid=accepted/queued semantics.
7. **Native Rust message assembly.** Pinned official solana-message and lookup-table implementations compile unsigned legacy/v0 messages. Inputs include explicit payer/blockhash, compute limit, optional u64 priority fee and raw lookup snapshots. The compiler reserves all signatures, returns required signer keys and rejects packets above 1,232 bytes.
8. **Derived finalization/settlement plans.** Permissionless finalization derives the tally and new payout-claim addresses, uses the caller's rent payer and adds 400,000 CU. Settlement derives claim destination ATAs and adds its source-documented 400,000-CU budget. Neither function implements payout eligibility, settlement math or a keeper loop.
9. **Release/CI checks.** A local CI entry point installs from lockfiles, runs the full gate, checks npm packaging and compares deterministic source archives. A read-only Linux/macOS GitHub workflow has pinned checkout/setup-node action commits and tool versions. It is configured locally and has not run on a remote.

## Public interfaces

Existing order, state, lifecycle, purchase and journal APIs remain available. New primary entry points:

| Concern | Rust | TypeScript |
| --- | --- | --- |
| Complete instruction bindings | `bindings_lev`, `bindings_vault`: `build_<method>_instruction`, `<Method>Accounts`, `<Method>InstructionArgs`, `decode_instruction` | `levBindings`, `vaultBindings`: `build<Method>Instruction`, account/argument interfaces, `decodeInstruction` |
| Admin/remaining metadata | `bindings::AdminApproval`, `BindingOptions` | `BindingOptions.adminApproval`, `remainingAccounts` |
| All vault state | `vault::decode_vault_account`, `VaultAccount`; types in `bindings_vault` | `decodeVaultAccount`, `VaultAccount`; types in `vaultBindings` |
| Shared account/return formats | `vault::decode_payout_tally`, `decode_activity_outcome`, `decode_payout_outcome` | `decodePayoutTally`, `decodeActivityOutcome`, `decodePayoutOutcome` |
| Additional PDA helpers | `vault::derive_product_registry_for`, `derive_trader_state_for`, `derive_payout_claim`, bond/cap/claim/tally/ATA helpers | Corresponding camelCase helpers |
| Native messages | `transaction::{compile_unsigned_transaction, compile_evaluator_batch, decode_lookup_table}` and typed input/result/format/error types | Existing `compileUnsignedTransaction`, `compileEvaluatorBatch`, `decodeLookupTable` |
| Finalization/settlement | `settlement::{build_finalize_pass_plan, build_settle_claims_plan, FinalizePassInput, SettlementClaim}` | `buildFinalizePassPlan`, `buildSettleClaimsPlan`, corresponding input types |
| Feed identity | Canonical `journal::feed_id` | `journalFeedId` |

`docs/BINDINGS.md` contains family lists, a typed admin example, codec bounds, vault allocation behavior and native transaction usage. `docs/INTEGRATION.md` covers purchase and evaluator integration. The explicit-account layer does not imply that a normal wallet can sign the sector_authority PDA for a CPI-only method.

## What was actually checked

- **115 Rust tests:** 35 SDK tests plus all 80 tests from the unchanged canonical journal crate. Original signing, codec, property, chain, proof and session tests remain intact.
- **43 TypeScript test groups:** all instruction families, nested argument fields, exact integer ranges, dynamic admin modes, all account records, every truncation of representative records, trailing bytes, malformed enum/flag/count/bump values, malicious vector lengths, fixed IDs, remaining groups, tally/outcome semantics, finalization/settlement plans and message boundaries.
- Existing **577 order**, **70 lifecycle**, **24 extended lifecycle/state** and **2,435 journal** parity cases still pass, including all 17 original signed orders and original canonical journal/hash vectors. This does not claim replay of all 2,645 upstream engine vectors or the full evaluator/verifier campaigns.
- **516 additional instruction cases** span every one of the 43 source methods. Independent Python Borsh packing agrees with both languages on complete decoded fields, exact data bytes and ordered account metas/signers/writability.
- **108 additional vault records** cover all six source account types, integer boundaries, enum values, canonical address/bump and both build profiles, with independent byte packing/PDA derivation. Registry fixtures include nonzero allocation padding.
- **344 compiled legacy/v0 comparisons** across all 43 methods agree on accepted construction, packet size, payer, blockhash, signer set and every resolved instruction/account privilege. Rust-produced bytes are independently decoded by web3.js. All are unsigned test messages; these are not successful contract executions.
- **Only 54/344 compiled messages are byte-identical.** The official Rust and JS libraries order certain account keys differently. This is an explicit result, not a failed canonical argument codec. Never transfer signatures between differently serialized messages. Canonical order messages, instruction data and journal bytes still agree byte-for-byte.
- **Browser-target smoke: 78 modules**, executed in an isolated JavaScript runtime without Node process/Buffer globals. It exercises full admin/vault bindings, purchase/finalization/journal plans, i128 and hashes. It is not a real browser-extension/wallet integration test. Fixtures, source snapshots, manifests and operational files are excluded from the runtime bundle.
- **Local CI passed**: full checks, formatting, warnings-denied clippy, all generated/source evidence checks, npm package allowlist (**73 dist/metadata entries**) and deterministic source archives. There are **167 pinned immutable fixture/source files**; all 61 milestone 3 immutable files remain byte-identical.
- The upstream-drift check passes against all three read-only repositories. Their tracked files remain clean. Lev remains main/ahead 18 with its six existing .DS_Store files; vault/shared remain clean.

New instruction/account cases are explicitly synthetic and not upstream-generated or chain captures. Source declarations, original vectors and independent byte construction serve different checks; a structurally valid synthetic argument can intentionally violate a business rule.

## Exact final artifact verification

The delivery includes a source tar.gz, SHA256SUMS, release-manifest.json and VERIFICATION.json. Acceptance requires matching repeated archive hashes and a successful full gate from a fresh extraction of the exact delivered archive after a locked dependency install. VERIFICATION.json records the actual archive hash and exit results outside the archive, avoiding a report/hash self-reference. Source packaging includes all fixtures, the unchanged canonical journal crate, generated definitions, tests, tools, docs and CI workflow; it requires no contract folder at build time.

This is a reproducible source-workspace artifact. It is not a published registry package or a guarantee of identical compiled binaries across platforms. GitHub-hosted CI has not run because no remote exists.

## Decisions for the other workstreams

- **Backend:** map the canonical evaluator's exported batch bytes, kind/reason, markets, cu_limit and tx_format into EvaluatorBatchInput. The SDK consumes these unchanged. It does not choose a competing compute model, split the batch or rerun the engine. A direct dependency on the unpublished evaluator crate is not needed for this boundary; agreeing on its distribution remains optional future integration work.
- **Signer:** inspect the exact compiled message and independently fetched lookup contents. Typed decoding and correct source flags are useful primitives, not authorization. Observe the message byte-ordering distinction when collecting signatures.
- **Frontend:** all trader bindings and source state/event/error types are available. Refresh wallet/config state before purchase/reset; keep integer values lossless; distinguish queued claims from transferred tokens. Account decoders do not authenticate an RPC server.
- **Verifier:** canonical journal codecs/hash primitives remain shared while recording and replay remain independent. No recorder implementation or evaluator decision logic is introduced.
- **Keeper:** use the vault typed methods and settlement plan from the existing keeper. The SDK does not operate heartbeat scheduling, databases, retries or settlement math.
- **Admin:** use source-derived admin keys/config and the explicit signer mode. Vault/lev initialization still depends on knowing the binary's compiled admin-key profile. Source-bound configuration does not attest a deployment.

## Remaining external gates and Claude handover

No source instruction family or source-defined account decoder in the requested scope remains unimplemented. The remaining gates require external evidence or separate authorization:

1. Final accepted contract revisions, build features/admin profiles, actual IDs/genesis, reproducible IDL generation, binary hashes and independently checked deployed code. The current source profile is deliberately not enabled for devnet/mainnet.
2. Live wallet/RPC/validator/settlement integration. No transaction was signed/submitted, no wallet prompt was exercised, and no contract program was built/deployed. Unit/parity success does not establish economic validity or live product behavior.
3. Final exported vault vectors/layout artifacts for PayoutClaim/BondPosition/BondCapTracker and the complete IDL would strengthen owner handover. Their omission is no longer an SDK implementation blocker: local source-checked codecs are complete.
4. Run the configured CI on the eventual remote, review registry distribution/licensing and release policy, then authorize commits/remote creation/publication separately. A directly typed evaluator crate adapter can follow an agreed immutable evaluator distribution if desired; it is not silently implemented by copying the engine.

No unresolved source ambiguity blocks the implemented development binding surface. No claim of production readiness, deployed integration or full contract correctness is made.

## Changes and Git

Compared with the preserved milestone 3 archive: **141 new source/artifact files, 20 modified files, no deletions**, excluding ignored build/scratch/generated graph output. The 141 additions include 104 unchanged upstream Rust source snapshots, two independent synthetic corpora, typed/generated bindings and parity helpers, native transaction/vault/settlement modules, tests, CI workflow/tooling, BINDINGS guide and this report.

Modified files are Cargo.lock, Cargo.toml, README.md, compatibility/inventory.json, compatibility/manifest.json, crates/setl8-sdk/Cargo.toml, crates/setl8-sdk/src/lib.rs, crates/setl8-sdk/src/wire.rs, docs/COMPATIBILITY.md, docs/INTEGRATION.md, docs/STATUS.md, package-lock.json, package.json, packages/typescript/package.json, packages/typescript/src/index.ts, packages/typescript/src/journal.ts, packages/typescript/test/journal.test.mjs, tools/browser-smoke.mjs, tools/extended_evidence.py and tools/release.py. The source snapshot/fixture paths and hashes are individually listed in the compatibility manifest; generated outputs are regenerated and compared by the gate.

Cargo adds **16 registry lockfile packages** for native Solana message/lookup support; no earlier registry version is changed. Exact new direct dependencies are solana-message 2.4.0, solana-hash 2.3.0, solana-address-lookup-table-interface 2.2.2 and bincode 1.3.3. The npm dependency graph is unchanged. The SDK version changes to dev.4 while the unchanged source protocol retains interface v1.

The SDK remains a new local repository on main with **no commits and no remote**. Git author identity remains Rovik <therovikdev@gmail.com>. All work is uncommitted/untracked for review; git diff alone does not show the complete new repository. No contract edits/builds, remote creation, commits, push, package publication, deployment, private-key handling, signatures or submission occurred.
