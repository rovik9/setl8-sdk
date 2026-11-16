# SDK handoff: isolated P30 action/history dev.6 candidate

Date: 2026-11-02. Status: implemented and locally verified, **awaiting Origin review/adoption**. This report describes the exact artifacts below. It does not authorize execution or consumer repinning.

Workspace: `/Users/rovik/Documents/setl8-sdk/candidates/p30-devnet-actions-dev6`. Version: `0.1.0-dev.6`. Profile: `p30-devnet-actions-2026-11-02-v1`. Initial operational consumer allowlist remains **post_journal only**. All other lifecycle/failure/settlement actions have separate gates. Accepted parent dev.4 and isolated dev.5 are unchanged.

## Implemented public interfaces

Rust exports `setl8_sdk::p30_actions`; TypeScript exports `p30Actions`. The new `Context` requires the exact action descriptor, unchanged dev.5 base descriptor, trader, challenge ID and account size. It binds one account and the fixed P30 program identities. It cannot take arbitrary program IDs or authority overrides.

- `prepare`, `validate_instruction` / `validateInstruction`, and `compile`: unsigned instructions and legacy messages for 13 actions. Actor, account identities, source account order/privileges, snapshots, explicit compute limit and full packet size are checked. No automatic format/LUT fallback or operational signing callback is added.
- Evaluator actions: post_journal, report_fail, confirm_pass, reject_pass, touch_activity. Bound-trader actions: request_advance, cancel_pass, release_account. Permissionless explicit-actor actions: finalize_pass, reconcile_product, begin_heartbeat, settle_claims, finalize_heartbeat.
- Journal requests carry canonical evaluator bytes unchanged, with sorted markets and explicit compute budget. Structural, sequence/head/time/Meta/Fail-reason checks are included. There is no evaluator/engine implementation, economic replay, sample generation or rebatching.
- `decode_claim` / `decodeClaim`: exact owner/discriminator/138-byte layout/PDA/bump and bound wallet/product/trader-state/request identity. One-account settlement requests support 1..6 distinct claims with source cycle eligibility checks.
- `decode_tally` / `decodeTally`: exact owner/PDA/25-byte SL8TALLY v1 body and complete consumption.
- `decode_btc_market` / `decodeBtcMarket`: exact owner/discriminator/128-byte layout/PDA/bump, BTC0/class6/feed/maxAge15, bounded status/session count. Returns quantity/session fields for backend admission. A successful decode alone is not permission to trade.
- `decode_queued_receipt` / `decodeQueuedReceipt`: exact lev PassFinalized event-CPI parser and correlation to the bound account, phase transition, amount and request. Queued means accepted, not paid.
- `map_settlement_history` / `mapSettlementHistory`: canonical one-claim settle instruction and direct SPL TransferChecked mapping with pool/mint/ATA/vault-authority/decimals/outer-index/stack/amount checks. Distinct ProcessedUnpaid, Partial and ClosedPaid results. Optional raw before/after claim records preserve debt/cycle semantics. Missing claim plus no transfer is rejected.
- `SettlementHistory::to_transport()` / `historyToTransport()`: lossless JSON fields, decimal integer strings, hex signature/hash and nullable cycle. Schema: `compatibility/p30-settlement-history.schema.json`.

All earlier dev.4 generic bindings/codecs and dev.5 purchase/read interfaces remain available under their existing configuration boundaries. No dummy development config bypass was introduced. Dependencies are unchanged; only the SDK's own package versions changed in lockfiles.

## Exact local artifacts

Source archive: `candidates/p30-devnet-actions-dev6/work/release-a/setl8-sdk-0.1.0-dev.6.tar.gz`

SHA-256: `7ac5a6b5f65b45a85c5911e697058cadc362a5cf5ebe6989a988c2522bdde9b2`

353 files; two independently generated local archives are byte-identical. Candidate provenance covers 352 source files, excluding its own manifest. No local dependencies, graph output, build output or work folders are included in the source archive.

Npm archive: `candidates/p30-devnet-actions-dev6/work/release-a/setl8-sdk-0.1.0-dev.6.tgz`

SHA-256: `ac7067ccd66c3462456c7daaf6e357c81ef086dec9ad761fd6a564d00bec62db`

85 entries, package metadata plus built library only. No tools, receipts, fixtures, compatibility manifests or operational files. Two npm packs are byte-identical. Packages remain private and local; nothing was published.

Candidate manifest `compatibility/p30-actions-candidate.json` SHA-256: `2dcac92529b7ef1418d89e23cd239e95ce3bdefbed974e41ea4a0e290192729b`.

Action descriptor `compatibility/p30-actions-descriptor.json` SHA-256: `00d100163f8d246156d4419cae7ba972ae2b005828069aa359693a543c9a517e`.

Unchanged base descriptor SHA-256: `077ff530b2e8b48e676622dd1d5b1369e9c99d5c3ddcd8e5e7edd315783bd6b6`. Unchanged dev.5 historical candidate manifest SHA-256: `012c1d9bc861d89b3898b3fc1597d2cfa3c6aae4f18b524fa906ed1fc7f70b0b`. Historical dev.4 compatibility manifest SHA-256: `37fddcf5f344faa84c82a373368ba6a3bde2a2a5b7d0ec9a2724fdad579e99ad`, still deployment_verified=false.

The source manifest and descriptors are versioned separately; do not use dev.5's historical source list as a dev.6 source list. `tools/p30_actions_evidence.py` checks this chain and refuses to rewrite the old manifest.

## Verification performed

`npm run check` exited 0 on the pinned local toolchain. Evidence: `candidates/p30-devnet-actions-dev6/work/dev6-verification/full-gate.log`.

- 128 Rust tests passed: 48 SDK tests plus 80 unchanged canonical journal tests. This includes five new action/history groups. No failures.
- 57 TypeScript test groups passed, including six new action/history groups. No failures.
- All earlier fixture/source checks, canonical source signature/order vectors and 577 order parity cases passed. Lifecycle/extended/journal/full-binding suites passed, including 2,435 journal valid/malformed cases, 516 instruction cases across 43 historical methods, 108 vault records and 344 generic legacy/v0 compiled-message comparisons.
- New scope: 15 action cases across 13 methods, including 1/2/6-claim requests; exact programs/data/ordered metas/flags; full unsigned packet sizes; Rust/TypeScript resolved message semantics and history/transport parity. One of 15 new packets is byte-identical. Official compilers may order keys differently; signing must target the actual serialized message.
- Necessary snapshot guards, wrong actors/owners/descriptors/CU limits, pass balance/tally/flat/tight/pending/delay/cap fields, journal head/hash/markets/time/reason, claim count/duplicates/cycle processing, and exact reader lengths were checked. History refusals cover missing transfers, wrong provenance flags/hash/signature format, pool/mint/destination/authority, amount/decimals and outer/stack association.
- Browser tests passed: full library bundle 82 modules; all 15 new prepares/compiles, BTC/tally readers, actual queue event and actual history mapping/transport work without Node globals. Fixtures/manifests/tools are excluded from the bundle.
- Both operators' archived public receipt hashes, all five unique transaction signatures, expected programs/discriminators, actual direct token transfer and recipient balance delta were checked offline. Rust separately verifies the archived Ed25519 signatures. No new RPC requests were made by this SDK work.
- Rust formatting and clippy all-targets with warnings denied passed. AST-only `graphify update .` completed inside dev.6, with no semantic API calls.
- Fresh extraction of the exact source archive passed offline locked npm install, build, candidate hash verification, five new Rust groups, six new TypeScript groups, action fixture reproduction, public receipt verification, action/history parity and browser checks. Log: `work/dev6-verification/exact-archive.log`.
- The exact npm archive passed a separate offline `npm ci` and import/identity smoke using the already pinned dependency graph. Log: `work/dev6-verification/npm-package-audit-locked.log`. An initial unlocked offline install could not resolve uncached registry metadata; using a lock derived from the unchanged dependency graph resolved it without network requests or dependency changes. This is a local locked-install check, not remote registry publication or multi-platform CI.
- Preservation audit compared all 294 dev.4 source-archive files and all 312 dev.5 files with their accepted workspaces: byte-identical. Their archive hashes remain `5acde8df3fc4be31dbcb80106b7a7d491a5e60bd8d37d67da62dda0d19e33fbd` and `b95cd2ccc6351c393e98db4acd069df7df23ee027e155d85b04c5559fec4e84f`. All 167 historical immutable fixtures/vendor records remain unchanged.

## Actual A1 settlement evidence and limits

Origin's two-operator result SHA-256: `a0a2dac9a04b1c430b5bbfd993b062de2f7107abbdafcb0e6b17cea905fa7566`. Public raw replies/provenance are packaged under `fixtures/p30-day2/`; synthetic ABI/state cases are separately labeled in `fixtures/p30-actions-synthetic.json` and are never for submission.

A1 account `A3ncHBKQRrRNKVaeH9WuhMmwZ22BNoKyeCFsxK6ZwpvU`, trader `7urBRSkXz6jAoz7j4QnVjgWWVLUxV6nzjZxNEWhxkLeF`, claim `71ufTEdhUJ8j7HUuyKvLSFWgtxPiL55vX7GsjYuYjCpW`, request 1: already paid and closed. Settlement signature `5pJzbJEzCQF553XDF8gZbeY2zyxoHCrtMKFAPra8rSNQRNA5tNFpYAyj5Qbdwnw2gxshjbYWNQTso8B16dJaoPet`, slot 517852840, outer index 1, blockTime 1793621995. Packet SHA-256 `b5b4e6c1bbfdf4bc2cb83f50558edaee85dd0ac3c866cca02ed09fc349a05295`.

Direct classic SPL TransferChecked, stack height 2, transfers 200000000 micro test-USDC from the expected vault pool/mint/authority to trader ATA `2VTVHhX2HobDML2L49oqSkkVS8RiL21c87TitsmLH7j2`. Balance 99933736000 → 100133736000; claim post-lamports 0. The actual finalize PassFinalized event correlates amount/account/phase/request. Raw claim fields/cycle were not archived; mapped cycleId is null, with no invented claim snapshot. Two named operators are corroboration, not an attestation of infrastructure independence.

This is genuine separate A1 rehearsal-trader history. It is not J95 owner history or proof that a new wallet-signed app trade traverses backend/evaluator/signer/devnet. Do not fund, finalize, settle or replay A1 again.

After packaging, Origin supplied an additional read-only readiness snapshot. Without changing the sealed library/archive, the candidate BTC reader and base RuleSet/Config readers decoded both operators' bytes. Input result SHA-256 `256634fd9fafaa6bb84b663d485fa901f475d1742e714234a1cac20ef41c93b1`. Slots 517933261/517933276 match fields: BTC0/class6/status1 (enabled), expected source-2 feed hash, maxAge15, qtyStep200, qtyMin200, maxNotionalUsd1000000000000, one session [0,10080], quoteConvMarket65535, bump253. RuleSet1/fee40bps; config evaluator9kSc..., passDelay86400, paused0, currentRuleset1. There is no separate source field in Market: source2 is the feed-hash mapping. Output: `work/dev6-verification/readiness-decode.json`. This snapshot is readiness evidence, not current execution admission/GO.

## Sources, changed files and Git

Current inspected heads: lev `b4bfab346bc4569aa9cec548d69f39f2b292091e`; vault `4ca958c7b958a3de2e07cc9060cf3a4a93060396`; shared `3b0580c47979387e03f11c280d93a5870c66cd3e`. Lev diff against historical ABI pin `2c70883ac805f02844530cab5989a98f769ef73e` is empty for `programs/setl8-lev-trading`, `crates/evaluator/src/codec.rs` and `crates/journal-types`. No tracked contract-source changes were present at inspection. Existing untracked lev .DS_Store files were preserved; vault/shared worktrees are clean.

41 files were added relative to the dev.5 archive: six compatibility/spec/schema records; Rust action/spec modules, test, parity example/support; TypeScript action/spec modules and test/support; usage doc; synthetic fixture; 16 archived-public-history/provenance/normalized files; eight new evidence/vector/parity/browser/public-verification tools. Twelve files changed: Cargo.toml, Cargo.lock, package.json, package-lock.json, packages/typescript/package.json, Rust lib export, TypeScript index export, README.md, docs/STATUS.md, tools/lifecycle_evidence.py, tools/p30_evidence.py and tools/release.py. No files were removed. Full exact path list: `work/dev6-verification/changed-files.json`.

All code changes are inside the isolated dev.6 SDK candidate. This report is a new parent SDK handoff file outside the sealed source archive. The SDK repository has no commits/remote; there is no commit reference to report. No contract/consumer/runtime/vendor changes, keys, signing, transaction submission, deployment, push or publication were performed.

## Remaining work and decisions for other owners

1. Origin must review/adopt these exact source/npm hashes and consumer contract. Preserve accepted dev.4/dev.5 pins until that review. Candidate builders do not grant signing authority. Initial operational allowlist remains post_journal only.
2. Backend must provide authenticated/coherent/fresh chain snapshots and clock, current BTC session/rules admission, canonical evaluator bytes/budget, durable decision/evidence storage, idempotency and cursor recovery. Full-message signer policy and actual signing/submission require their separate reviewed gate and human authority.
3. History consumers must authenticate raw RPC evidence/finality/signatures and complete direct-CPI association; preserve original queue signature/slot/event bytes and settlement packet/metadata/provider observations alongside the mapped record. `(signature, outerIndex, claim)` is the idempotency key. The library is not a database or independent RPC verifier.
4. Later report_fail/pass/activity/heartbeat/payout workflows need separate consumer/signing review. The SDK supplies source-checked builders; it does not run the keeper or guarantee payouts. Unknown actual A1 cycle remains null unless authentic historical raw state is supplied.
5. No new upstream contract code change is required for this bounded candidate. Historical cached IDL omits touch_activity; the fixed source declaration is checked directly. A future complete canonical exported IDL/provenance release would simplify refresh, but is not silently synthesized or repinned here.
6. Partial P29c runtime exports remain outside this candidate. No combined runtime/news release was imported. Actual end-to-end app execution, independently verified deployed binary identity, remote CI/publication and any later release distribution remain outside these local SDK checks.
