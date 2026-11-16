# P30 SDK candidate completion report

**Implemented and locally verified: SDK 0.1.0-dev.5, experimental profile p30-devnet-2026-10-31-v1.** Status remains candidate awaiting Origin review. No consumer or evaluator runtime was repinned or accepted. This report sits outside the candidate archive so it can state the final archive/manifest hashes without circular hashing.

Candidate workspace:
`/Users/rovik/Documents/setl8-sdk/candidates/p30-devnet-dev5`

## Preservation and provenance

The candidate was created in a separate directory from the exact accepted 294-file dev.4 archive. All 294 original files in the parent SDK still match that archive byte for byte. Parent source/config/locks were not updated. Canonical contract repositories, accepted fixtures and vendor were not edited. Git remains uncommitted main; no remote, commit, publication, push, deployment, wallet access, signing or chain submission was performed.

- Accepted dev.4 archive SHA-256: `5acde8df3fc4be31dbcb80106b7a7d491a5e60bd8d37d67da62dda0d19e33fbd`.
- Historical compatibility manifest in both parent and candidate: `37fddcf5f344faa84c82a373368ba6a3bde2a2a5b7d0ec9a2724fdad579e99ad`; it still states dev.4 and deployment_verified=false.
- All 167 immutable fixture/source hashes and the historical inventory match.
- Cargo registry and npm dependency graphs are unchanged. Only SDK/workspace version metadata changed to dev.5 inside the candidate.

Historical checked ABI revisions stay lev `2c70883ac805f02844530cab5989a98f769ef73e`, vault `4ca958c7b958a3de2e07cc9060cf3a4a93060396`, shared `3b0580c47979387e03f11c280d93a5870c66cd3e`. The canonical wire interface remains `setl8-sdk-dev-v1`.

The public descriptor retains observed owner HEAD `dd0303c7aa6abd0a085cd3380ee9db2bba32c59b`, exact reviewed owner artifact hashes and previous finalized RPC observation at slot 517136109, about 2026-10-31 12:34:38 UTC. That HEAD is not described as the attested build commit. No new RPC observation or source-to-binary attestation was made during candidate implementation.

The three handoff hashes approved by Origin remain the descriptor's historical evidence:
- deployment JSON: `ccce15b4f0d25b5e6a93c43813f0d553cae4c02ea6cd702de54c3ea5aa4ecf54`.
- deployment Markdown: `672918a353e41fb76d7728d3893dde49dd1b5a63a152818237f6966d554dce3c`.
- demo Markdown: `dc841ff6fe6fd56ae11532dd950a48c72bc4fc035e74a63ef0a0c9eb5655fdc0`.

## Implemented API

Rust exports `setl8_sdk::p30_devnet`; TypeScript exports `p30Devnet`.

- `Descriptor`, `reviewed_descriptor()` / `reviewedDescriptor()`, and `Context::new` / `new Context`: exact 36-field public tuple and schema validation. Every field is required, strings only, no extra/unknown fields; altered cluster/genesis/program/image/admin/mint/provenance values are refused. TypeScript also refuses descriptor getters and unexpected prototypes. Minimal public constants are included for comparison; the owner evaluator/key-path object is not imported.
- `PurchaseInput` and `TestMint`: trader, exact u64 next challenge ID, tier 0–9 and one of the two reviewed test mints. The builder derives all 20 account metas, actual custom-admin vault and canonical classic-SPL ATAs. Caller cannot provide an arbitrary program, mint, destination or meta list.
- `build_open_account`, `build_open_account_plan` / `buildOpenAccount`, `buildOpenAccountPlan`: source-identical purchase encoding, trader=payer, required signer and 400,000-CU plan.
- `validate_purchase_instruction` / `validatePurchaseInstruction`: exact program, arguments, account order and instruction-level signer/writable privileges.
- `compile_purchase` / `compilePurchase`: unsigned legacy purchase, caller blockhash, optional exact u64 priority fee, compiler-owned budget instructions, zero signature slots and full 1,232-byte bound. No LUT or arbitrary application instruction parameter.
- Checked readers for WalletProfile, TradingAccount, SectorConfig, RuleSet, ProductRegistry, vault TraderState and VaultState. They retain owner/discriminator/exact-length/PDA/bump/structural checks; registry allocation padding is preserved. Config admin/vault/fee identity, current ruleset v1, vault mints/pools/SL8 identity and product ownership are additionally bound to this profile.
- `ReceiptExpectation` and `decode_opened_receipt` / `decodeOpenedReceipt`: exact event-CPI prefix/type/length/program plus trader, challenge, account PDA, tier, phase 1, ruleset 1, caller quote size and canonical genesis-hash correlation. This is not verification of finality, transaction success or inner-instruction origin; the app must authenticate those facts.
- Derivation helpers for the seven read paths, authorities, pool and token accounts.

Existing DevelopmentConfig behavior is unchanged. No P30 reset, payout, settlement, lifecycle/admin, journal-posting, order execution or live-runtime action API was added. Historical exports remain source-only and require their original configuration.

The usage guide is `candidate/docs/P30_DEVNET_USAGE.md`. It includes actual Rust/TypeScript calls, new-wallet handling, pre-existing ATA requirements, current quote versus static descriptor distinction, confirmation/indexing responsibilities and exact scope limits.

## Verification completed

One successful full SDK gate, `npm run check`, exited 0 after the changed-area checks and fixes:

- **123 Rust tests:** 43 SDK tests, including eight new P30 groups, plus 80 unchanged canonical journal tests.
- **51 TypeScript groups:** 43 retained plus eight new P30 groups.
- New independent synthetic corpus: **8 purchases, 56 account records, 8 Opened receipts**. Python packs records from immutable IDL/source schemas; the official Solana oracle imports no SDK and derives expected PDAs, source-IDL metas and purchase-message sizes.
- Every decoded field, exact instruction bytes/metas and receipt fields match independent expectations and agree across languages. Tests include integer boundaries beyond JavaScript's safe-number range, every truncation, trailing bytes, wrong owner/address/discriminator/bump, malformed flags/enums/vector lengths, other products/mints/destinations, changed privilege bits, descriptor field mutation/removal/extras and preservation of the old configuration gate.
- Eight native/JavaScript compiled messages agree on packet size, payer, blockhash, signer set and resolved instruction semantics. **0/8 compiled packets have identical bytes**, because the official compilers choose different key orderings. This is explicitly not byte-equality certification of whole transaction messages. Actual wallet signatures must use the actual serialized message.
- Existing fixture parity remains green: 577 orders; 70 lifecycle cases; 24 extended cases; 2,435 journal valid/malformed cases; 516 full instruction cases, 108 vault records and 344 historical compiled-message comparisons. These are SDK fixtures, not evaluator/engine campaigns.
- Browser smoke passes with **80 modules**, including the P30 descriptor, unsigned legacy purchase, exact account read and receipt correlation without Node globals. No fixture, compatibility JSON file or operational file is imported into the runtime bundle. The minimal public review tuple is intentionally compiled into the P30 module.
- SDK Rust formatting and all-target Clippy with warnings denied pass.
- AST-only graph update completed: 2,617 nodes, 4,169 edges, 207 communities; no semantic API calls.

The first broad check stopped on the historical lifecycle tool's version assertion: it expected the package version to equal the preserved dev.4 evidence version. The candidate-only checker now validates the separate candidate evidence before checking its dev.5 package version. The historical manifest/generators were not rewritten. A test initially replaced the System Program key with itself instead of a different key; the test mutation was corrected. Two test-helper lint findings were fixed. The successful full gate above is after these corrections.

Full gate log: `candidate/work/p30-check.log`, SHA-256 `e960971aeb77e2c12007f73ec9de0425fa04e47c88c485db340edff74ad39978`.

## Exact local artifacts

| Artifact | SHA-256 |
|---|---|
| Source archive, 312 source files | `b95cd2ccc6351c393e98db4acd069df7df23ee027e155d85b04c5559fec4e84f` |
| Local npm package, 79 entries | `3e33090cf9193fd909f57ed75e10f9e59b9409e3c8a8f6c186272d8ee185f86d` |
| Candidate evidence manifest | `012c1d9bc861d89b3898b3fc1597d2cfa3c6aae4f18b524fa906ed1fc7f70b0b` |
| Public descriptor | `077ff530b2e8b48e676622dd1d5b1369e9c99d5c3ddcd8e5e7edd315783bd6b6` |
| Descriptor JSON Schema | `2a2072743b9f0f27daacc715b7ca6178f461f0459dd98c915905b05347ef87f9` |
| Rust P30 implementation | `16d09005c7bbcac0a8fabf789f5e3e591951d9b331d0815e6203554832db4e6e` |
| TypeScript P30 implementation | `987bf5c598786cd7ee6dc72d226cef2f44b1ac7886f3eb8ca8c72350b69a97a8` |

- Source: `candidate/work/release-a/setl8-sdk-0.1.0-dev.5.tar.gz`; a separate release-b creation is byte-identical.
- npm: `candidate/work/packages/setl8-sdk-0.1.0-dev.5.tgz`; contains only dist files and package.json. All 79 archived files were compared with the built package.
- Candidate manifest: `candidate/compatibility/p30-candidate.json`, covering 311 other source hashes and all preserved historical evidence.
- External verification record: `candidate/work/VERIFICATION.json`.
- Exact archive audit: `candidate/work/p30-artifact-x77e73gt/setl8-sdk-0.1.0-dev.5`.

All 312 source-archive members matched the final working candidate. A fresh extraction of that exact archive completed offline npm ci and scoped `npm run check:p30`, both exit 0: eight Rust groups, eight TypeScript groups, provenance/source hashes, vector reproducibility and all eight message/record/receipt parity cases. Dependency/tool caches were reused; no owner repository was required. No source was changed after packaging. The archive does not include this outside report or work logs.

Candidate Cargo.lock SHA-256: `c0fa4d51d39bc8a8c76241d20fc491d99d4803e253cf7fdaa22aeced99270a19`; package-lock.json: `5c02a87f7aab19b491b9f5e0368758ded4b4c02087f99bc2568a226edadf1289`.

## Exact source changes in the isolated candidate

Relative to the accepted dev.4 archive: **13 modified files, 18 additions, zero deletions**. No canonical encoding or vendored source changed.

Modified:
- Cargo.toml, Cargo.lock, package.json, package-lock.json and packages/typescript/package.json: candidate version and local checks; no dependency graph changes.
- crates/setl8-sdk/src/lib.rs and packages/typescript/src/index.ts: additive namespace exports.
- crates/setl8-sdk/src/transaction.rs: extract the existing compiler body to a crate-private helper reused by the bounded Rust purchase wrapper; preserve the existing public configuration API.
- tools/lifecycle_evidence.py: distinguish the candidate package version from immutable historical evidence.
- tools/browser-smoke.mjs: add the P30 browser path.
- tools/release.py: version a separate candidate correctly and record its evidence hash.
- README.md and docs/STATUS.md: identify the isolated candidate and clearly retain historical dev.4 coverage.

Added:
- compatibility/p30-descriptor.json, p30-descriptor.schema.json and p30-candidate.json.
- crates/setl8-sdk/src/p30_devnet.rs and p30_descriptor.rs.
- packages/typescript/src/p30-devnet.ts and p30-descriptor.ts.
- crates/setl8-sdk/tests/p30_devnet.rs; examples/p30_parity.rs and examples/support/p30_case.rs.
- packages/typescript/test/p30.test.mjs and p30-support.mjs.
- fixtures/p30-synthetic.json.
- tools/p30-oracle.mjs, p30-parity.mjs, p30_evidence.py and p30_vectors.py.
- docs/P30_DEVNET_USAGE.md.

The parent SDK gains only the separate candidates directory and this report alongside the earlier assessment/proposal; its 294 archived dev.4 files are unchanged.

## Remaining gates and concrete limits

No required code, lint, parity, browser or packaging check is left unfinished for the approved candidate scope. Origin must still review the candidate before any consumer adoption; no consumer export/repin was performed.

App/backend admission must refresh devnet genesis/program image identities and current account/token snapshots, validate initialized test-token ATAs, obtain a valid blockhash and authoritative exact quote, and authenticate purchase success/finality plus delayed indexing/reconciliation. Descriptor equality is not ongoing deployment attestation. The actual browser-wallet purchase/confirmation/dashboard journey has not run in this SDK task.

In the reviewed 31 October handoff, payout claim/funding/before/after fields were null and demo steps 5–7 were marked not yet despite completed-sounding scenario prose. This candidate supplies no later chain observation and makes no claim about the current payout state. The deferred runtime export, source/build/IDL provenance gaps, compute-ceiling/mock-verifier findings and any real authority remain outside candidate acceptance. Owner files and prose were not edited.
