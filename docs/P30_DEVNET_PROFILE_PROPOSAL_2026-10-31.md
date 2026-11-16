# P30 devnet purchase/account-read profile — handoff review and proposal

**Proposal only.** Origin selected the existing P30 rehearsal for isolated app testing. The new owner handoff is sufficient to specify and review a narrow, explicitly experimental SDK candidate for unsigned purchases and checked account reads. It does not make dev.4 compatible with devnet, accept the pending evaluator runtime, or establish production/payout readiness. Implementation and candidate export await Origin review; no accepted SDK manifest or source pin changes in this assessment.

This follows the time-bounded [earlier deployment assessment](DEVNET_DELTA_2026-10-31.md). Its missing-file statements describe 12:37 UTC; the three files below have since arrived. Reused finalized-RPC evidence is from slot **517136109**, about **12:34:38 UTC** on 31 October. No fresh RPC observation, full suite, campaign, build, signing or submission was performed for this delta review.

## Newly arrived evidence

Read and hashed at **2026-10-31T12:50:56Z**; unchanged when the targeted identity/PDA comparison completed at **12:51:59Z**. Paths are relative to `/Users/rovik/Documents/setl8-lev-trading/`.

| Artifact | SHA-256 | Bytes | Filesystem modification time, UTC |
|---|---|---:|---|
| `handover/devnet-deployment.json` | `ccce15b4f0d25b5e6a93c43813f0d553cae4c02ea6cd702de54c3ea5aa4ecf54` | 15,079 | 2026-10-31 12:43:24.662326 |
| `handover/devnet-deployment.md` | `672918a353e41fb76d7728d3893dde49dd1b5a63a152818237f6966d554dce3c` | 18,503 | 2026-10-31 12:43:24.662505 |
| `handover/devnet-demo.md` | `dc841ff6fe6fd56ae11532dd950a48c72bc4fc035e74a63ef0a0c9eb5655fdc0` | 7,401 | 2026-10-31 12:43:31.419919 |

Filesystem times are observations, not an embedded author attestation. JSON format is `setl8-lev-trading-devnet-deployment`, version 1. These files were untracked at inspection; observed committed lev HEAD remains `dd0303c7aa6abd0a085cd3380ee9db2bba32c59b`, with owner tool/script/doc edits in progress. They are content-addressed working handoff artifacts, not a committed release.

## Identity checks and what they establish

Twenty-four identity entries in the JSON agree with the earlier report's finalized or independently derived values: genesis, both program IDs and image hashes, upgrade authority, config/ruleset/registry/vault/pools, sector/event authority, mints, evaluator, fee wallet and throwaway admin keys. Sizes also match. The decisive deployed tuple is:

- Devnet genesis `EtWTRABZaYq6iMfeYKouRu166VU2xqa1wcaWoxPkrZBG`.
- Lev `HmkvQfgCMnihGzdZE1FTKVacZN76JS9bfEu2QBJBAdvY`, image 862,704 bytes, SHA-256 `03b0333240a531af718f297d803d512efaf2cb5cd1edf21712e0734e179343ee`.
- Vault `qmeDsSeK7eFSU8aNoqLFJxZstoMA3EgMrcsuMFjsF2Z`, image 535,712 bytes, SHA-256 `ef6bbe719c466006795c43eb1cf708a9e1fec42c92b4e29e7c66a9bf61a0f15c`.
- Rehearsal vault admin pair `HiB78C1x7TMsHzkAzvxwaVGvkFCPFdxy4WzcV2NmE9i2`, `2hdsCzasnWDo96STaZYNWaFUoHWt5qLQGrMTwGqU5HtH`, deriving vault state `G7qpP8L2kXGP7VYuvhioEQLEuWxUngxDmxqxEqnpUCbT`.

The JSON's frozen plain lev localnet hash `43fdd9356c774ea343686e5f6bf781b998a01670664c2af6b8233bf97f22bc1b` agrees with previously reviewed build-script evidence. The default-build hash is separately identified; it is not the deployed image. The rehearsal's scratch program/admin substitutions and localnet features were established in the earlier assessment, rather than inferred from the genesis or program name.

An offline check using the existing Solana PublicKey implementation independently derived and matched **44 PDAs**: config, ruleset, sector authority, event authority, registry, custom-admin vault state, payout tally, two pools, 21 market PDAs and 14 example trading-account PDAs. The new payout-tally address `8MNMVmXC2zDyrfuy2ABAya4mrNHFsCeXNhf6VQ8paaBK` is **derived**, not newly fetched from chain. Likewise, derivation of all example/market addresses proves seed consistency, not their current chain contents.

All ten JSON tier size/price pairs, challenge fee 40 bps, reset ladder, pass delay 86,400 seconds and six-decimal test mints agree with the earlier finalized account-field observation. `lookup_table` is null. The manifest lists the 21 launch markets; the earlier chain config had an additional unpriced attack-test market, so the app still needs the explicit launch list rather than treating `market_count` as a tradability list.

No ABI/layout work was repeated: the already checked source comparison found purchase/reset declarations and relevant account layouts unchanged, with vault `4ca958c7b958a3de2e07cc9060cf3a4a93060396` and shared `3b0580c47979387e03f11c280d93a5870c66cd3e` unchanged. This review does not certify evolving owner tool code.

## Demonstrated versus described future steps

The handoff now supplies the A1 purchase, journal and phase-1/phase-2 request/confirm signatures, agreeing with the earlier owner run record. This review does not independently fetch or replay these transactions; the prior targeted transaction lookup was rate-limited. Earlier finalized RPC did independently establish A1's 207-byte account and the deployed program/state identities.

The JSON `payout` fields `claim`, `pool_funding`, `trader_balance_before_micro_usdc` and `trader_balance_after_micro_usdc` are all **null**. Its example-signature map has no successful delayed `finalize_pass`, `begin_heartbeat`, `settle_claims` or `finalize_heartbeat` examples. The demo explicitly marks steps 5–7 **not yet**. A1's expected earliest delayed finalization remains **1 November 2026 at 12:20:34 UTC / 5:50:34 pm IST**.

Consequently, the A1 role text claiming the pass is finalized and payout paid, and the past-tense descriptions in demo steps 5–7, must be read as scenario descriptions. They are not demonstrated receipts. Origin should request conditional/pending wording from the owner and keep the app's payout state pending until actual finalized claim/settlement/balance evidence arrives. No owner documents were edited here.

The earlier compute-ceiling and mock-proof/verifier findings remain undisposed by these three new artifacts. They do not prevent defining unsigned purchase/account-read bindings, but they prevent an unrestricted runtime/verifier/settlement readiness claim. Existing purchase-plan budget 400,000 CU has recorded sample headroom; this is not a new exhaustive compute certification.

## Proposed additive SDK candidate

Suggested release identifier **`0.1.0-dev.5`**, experimental deployment-profile schema **1**, profile ID **`p30-devnet-2026-10-31-v1`**. These are proposed names, not exported APIs. Keep canonical wire interface `setl8-sdk-dev-v1`: no wire-format change was found. Profile identity and allowed deployment scope must be explicit additional fields, not inferred from a cluster string.

1. Add an isolated Rust/TypeScript experimental namespace for a P30 deployment context, unsigned `open_account` plan, receipt-correlation `Opened` decoding, and PDA/owner/discriminator/length/bump-checked readers for WalletProfile, TradingAccount, SectorConfig, RuleSet, ProductRegistry, VaultState and the related vault TraderState. Reuse the existing checked layouts and encoding. Keep the current DevelopmentConfig constructor and its source-ID/localnet rejection behavior intact.
2. Take a caller-supplied, reviewed **public** deployment descriptor: exact profile/schema ID, devnet genesis, program IDs/image hashes, public admin pairs and expected vault/config/registry identities. The app owns this environment data. Candidate evidence records the three artifact hashes, prior observed slot/time, historical ABI source pin and observed owner HEAD. Exclude key paths, credentials, signers and operational files. Do not import the evaluator object or whole deployment JSON blindly.
3. Derive vault state from this descriptor's reviewed admin pair, then verify the expected state/pool identities. Restrict the profile to the two explicitly identified classic-SPL test mints and correct public fee/vault destinations. Use exact integer amounts; the app/backend supplies current account snapshots and quote/reconciliation. The SDK transports unsigned instructions and checked records; it does not create authoritative eligibility or pricing policy.
4. Use legacy unsigned transaction preparation for the initial purchase path; the handoff created no lookup table. Preserve existing explicit-budget/full-packet checks. Refresh genesis, program image identity and relevant mutable account snapshots before the app enables a transaction; a stale observation is not continuing deployment attestation. The SDK itself need not acquire RPC data.
5. Scope the candidate to purchase/account read and purchase-receipt correlation. Reset submission, evaluator lifecycle/admin operations, journal posting, delayed pass finalization, heartbeat/settlement, payout execution, live market admission and production authority are outside this candidate. Existing reset ABI remains checked historical evidence, not a newly enabled app action.
6. Validate the additive candidate with targeted Rust/TS profile/PDA/reader/purchase parity and refusal checks: wrong genesis/program/admin pair/mint/owner/PDA/bump; source-only and production identities refused by the experimental profile; old DevelopmentConfig behavior preserved; known A1/config data when appropriate public byte fixtures are supplied or captured; unsigned legacy purchase shape and fee-destination accounts. Reuse accepted codec/ABI evidence. No full campaign or global export is required for proposal review. Implementation checks follow the actual changed scope and repository gate.

Keep `compatibility/manifest.json` and all accepted snapshots/vendor files unchanged during proposal review. Any later candidate metadata must be a separately reviewed addition; a general `deployment_verified=true` claim is inappropriate for this narrow profile. The evaluator export and backend runtime pins remain unchanged. Purchase instruction construction/account reading does not call the deferred evaluator lifecycle API and can therefore be reviewed independently.

## Exact remaining facts and decision

**No missing address or wire-layout fact prevents this limited proposal.** Origin can review a precisely identified rehearsal profile now. What remains before implementing/exporting it is Origin's acceptance of the bounded profile tuple, scope and evidence limitations; that is the requested next review step, not a request to the human to choose an environment again.

The public owner artifacts still omit a full lev source/build commit, structured feature/re-key/build recipe provenance, IDL hash/generation provenance, embedded generation/observation time and slot, and compute-finding disposition. The vault source is given only as short `4ca958c` (previously resolved to the full revision above). These omissions limit release/reproducibility attestation. For isolated candidate work, explicitly retain the historical checked ABI source pin plus exact observed deployed hashes and content-addressed handoff; do not silently present current HEAD as the attested build source. The public destination token accounts are not individually enumerated, though their owners/mints are specified and the canonical ATAs can be derived; account ownership/mint/initialization still requires live snapshot validation before a purchase.

`handover/runtime-export-manifest.md` remains absent. It gates acceptance of the deferred runtime API release, not specification of this purchase/account-read profile. Day-two/payout receipts and corrected demo wording remain outside the narrow profile's completion claim. An actual app purchase/confirmation/indexing journey is also untested here and must be verified in its own integration scope after SDK candidate review.

Only this proposal document was added by the delta review. No key file or evaluator-key path was opened; no canonical source, accepted manifest, vendor, service or database was changed.
