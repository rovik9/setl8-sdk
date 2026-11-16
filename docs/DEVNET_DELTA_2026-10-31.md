# Devnet delta assessment — 31 October 2026

Read-only implementation assessment for Origin Chat. No SDK source, pins, fixtures, vendors, contract files, services or databases changed. This new assessment is the only file added. No signing, submission, deployment, build, full test suite, export or publication was performed.

**Deployment is independently observed; SDK dev.4 deployment compatibility is not accepted.** The owner is actively running P30. Observations below are time-bounded, not a final owner release manifest.

## Evidence and revisions

- SDK remains `0.1.0-dev.4`, interface `setl8-sdk-dev-v1`, `development-source-only`, `deployment_verified: false`, supported cluster `localnet`. Git remains main with no commits and existing untracked work preserved.
- Current lev HEAD: `dd0303c7aa6abd0a085cd3380ee9db2bba32c59b`. SDK/backend historical pin: `2c70883ac805f02844530cab5989a98f769ef73e`.
- Vault: `4ca958c7b958a3de2e07cc9060cf3a4a93060396`; shared interfaces: `3b0580c47979387e03f11c280d93a5870c66cd3e` (0.5.0). These revisions are unchanged.
- Comparing the SDK manifest's source-file hashes: vault 53/53 and shared 22/22 match. Lev 112/121 match; five evaluator implementation files and four handover documents differ. `git diff` between the SDK pin and current HEAD is empty for `programs/`, `crates/engine/`, `crates/journal-types/` and `config/`. Purchase/reset instruction declarations, account layouts, canonical order and journal formats therefore have no source delta in this comparison.
- Public run record: `/Users/rovik/.setl8-devnet-lev/work-devnet/state.json`. Snapshot at `2026-10-31T12:37:02Z`: SHA-256 `ffc62d3860fd3c31ca6d1ed4a26e15b428d1cb7766af058d6236d5147965987b`, schema version 1, 135 transaction records. This file is changing as the owner proceeds.
- Independent read-only RPC: `https://api.devnet.solana.com`, finalized commitment, observed around `2026-10-31T12:34:38Z`, slot **517136109**. `getGenesisHash` matched the run record. Both executable accounts belong to the upgradeable loader; ProgramData image hashes match the recorded builds exactly, with no padding. This establishes the deployed bytes at the observed slot, not a reproducible source-to-binary build attestation or SDK acceptance.

## Exact deployed identity

Cluster: `devnet`; genesis: `EtWTRABZaYq6iMfeYKouRu166VU2xqa1wcaWoxPkrZBG`.

| Item | Observed value |
|---|---|
| Lev program | `HmkvQfgCMnihGzdZE1FTKVacZN76JS9bfEu2QBJBAdvY` |
| Lev image | 862,704 bytes; SHA-256 `03b0333240a531af718f297d803d512efaf2cb5cd1edf21712e0734e179343ee` |
| Lev ProgramData | `3yb1VTr3Vnkesw1KZpv7ix74doyXEow373AxWR5inxF5`; deployment slot `517131208` |
| Vault program | `qmeDsSeK7eFSU8aNoqLFJxZstoMA3EgMrcsuMFjsF2Z` |
| Vault image | 535,712 bytes; SHA-256 `ef6bbe719c466006795c43eb1cf708a9e1fec42c92b4e29e7c66a9bf61a0f15c` |
| Vault ProgramData | `AkTjG81Ky68b7S1EcvoC1vpBcysUAjRkzHxv8pBypRVb`; deployment slot `517131100` |
| Upgrade authority, both programs | `GxDJcsyKDk7iS3eAhDGigsTWmuBvzY5z8WkNhVPP2a9p` |
| Sector config | `BySmg4NH3BJfBgZcPFSGJP3acRmqySGE2LvNk8GUF8xn` |
| Ruleset v1 | `NFByy5LbVEvHCuEcuC1WVpZ5ModpNQb4nEXYdNhBTmj` |
| Product registry | `FUVukP8gz8kpxXXt3UbE4C3UCAcp31gRMqEacQvUP9pv` |
| Vault state | `G7qpP8L2kXGP7VYuvhioEQLEuWxUngxDmxqxEqnpUCbT` |
| Sector authority | `4RFsP8wDuZee6LbaSjShA8eqgt8oEfcRUW1bQKCgjSKe` |
| Event authority | `6VHXUR9bt5VL9kx913utojQXXsmthiiWj3T1USvjQCZy` |
| Test USDC mint | `2kBKxj3TYz2UbQfVcJ5xBbWscC5hrALq7MLzJi3c1fTx`, classic SPL, 6 decimals |
| Test USDT mint | `9qfVj2AgFpWVM4jowh2nNkQHcjKECPhJnWbkW9y71BVo`, classic SPL, 6 decimals |
| USDC payout pool | `UjqJZRCALei1whzfLJbX3J5p22hRyYrVF7v3xNPiKPi` |
| USDT payout pool | `HEhuquTgApHjVcAxtJ1HoURfru9WU8T9fUqhVGTRsuvF` |
| Evaluator | `9kSc8VXbUgRKwxcVaqBPnraZzE5eLT2cGP8bcqy7Kpb7` |
| Sector fee wallet | `98j1TXdxt77vsDVcLmABWyMP2bWXVoYqRg85nGVGvcth` |
| Vault SL8 wallet/admin A | `HiB78C1x7TMsHzkAzvxwaVGvkFCPFdxy4WzcV2NmE9i2` |
| Vault admin B, owner rehearsal table | `2hdsCzasnWDo96STaZYNWaFUoHWt5qLQGrMTwGqU5HtH` |
| Lev admins from config | `AbJ7iwVVrZHjkVgHmuKgUVdYW3qVRjLZNKnKECYR6Shf`, `BFbW5FYZTkUcJdxcxCDW4XM9rz4kgb4VatYEKR1bfitJ` |

Config/ruleset/registry/vault/mints and A1 were fetched from finalized RPC. Sector/event authority addresses were independently derived from source seeds. The programs are the **localnet-feature builds re-keyed in scratch copies with throwaway program IDs and admin keys**, as documented in `scripts/devnet-rehearsal.sh:121-163`; mock proofs are accepted. They are rehearsal deployments, not the default real-admin build. The plain frozen lev build hash recorded by the script is `43fdd9356c774ea343686e5f6bf781b998a01670664c2af6b8233bf97f22bc1b`.

Observed config: unpaused, current ruleset 1, pass delay 86,400 seconds, payout-window length 86,400 seconds, window cap 100,000,000,000 micro-USD. `market_count` is **22**: the 21 launch markets plus attack-test market 21, created after ruleset v1 and unpriced in it (`spread_e6[21] == 0`). A dashboard cannot treat that count as 22 supported tradable launch markets. Ruleset commission is 200 e6 per side for all eight classes; launch half-spreads are 100 e6. The scenario summary still calls them placeholders; the fetched fields carry the actual values.

## Purchase/reset and readers versus dev.4

1. **The supported configuration rejects this deployment.** Both Rust `DevelopmentConfig::new` and TypeScript `createDevelopmentConfig` demand localnet and the historical source IDs (`9NAdnJ7ySQqPYuPKu6d6wCbcaHHMnzwFT6xEcRfXX2a7`, `2Z6WNsj4hNhKhmK9Cj3sXV5San9VYhh8gwtyvBfpP6ft`). A direct call using the actual devnet tuple refused with the expected pinned-development error. Builders and checked account readers transitively enforce this gate.
2. **Changing only those IDs would still derive the wrong vault.** Dev.4's `default` and `localnet` vault profiles hard-code the original compiled admin pair. With the deployed vault ID they derive `Gm8CzQTgsBiPaBv1YE7dPhrYmJPmDYV9XnbTNQYtp6jt` and `3BeRUvN9BbvE1B1rN3xWhiG6UV9NSVJyFehLuhCsZFXK`. The rehearsal admin pair instead derives the observed vault `G7qpP8L2kXGP7VYuvhioEQLEuWxUngxDmxqxEqnpUCbT` (bump 254). No guard bypass was added.
3. **No purchase/reset ABI or account-layout drift found.** `open_account(tier_index: u8)` and `reset_account(prev_challenge_id: u64)` retain their account order, flags and encoding. Live account sizes match the cached layouts: TradingAccount 207, config 270, ruleset 552, registry 621 and vault state 290. Low-level field readers were used for inspection only; this is not successful use of dev.4's owner/PDA/config-checked readers against devnet.
4. **Checkout must show the current chain cost plus the fee.** Ruleset `fee_bps == 40`; the program adds `ceil(price * 40 / 10_000)`. Tier 0 is 30,000,000 micro-tokens plus 120,000 = **30.12 test tokens**, excluding SOL fees/rent. The vault's 6,500-bps split applies inside the base price; it is not an extra checkout surcharge. Fee and vault destinations are distinct wallets.
5. **Reset is a new account in the failed phase.** Its base is the current registry cost for the failed account size multiplied by the phase ladder, rounded up; the same additional fee applies. The registered ladder is `[10000,11500,12000,12750,13000]`, max payout count 4. Held, banned, violation-failed and already-reset records have distinct refusals. The existing SDK transports fields; it does not provide an authoritative quote, eligibility decision, owned-account index or reconciliation service.

The ten observed size/base-price pairs, in micro-USD/micro-tokens, are unchanged between the ruleset and registry:

| Account size | Base price |
|---:|---:|
| 2,500,000,000 | 30,000,000 |
| 5,000,000,000 | 55,000,000 |
| 10,000,000,000 | 99,000,000 |
| 15,000,000,000 | 145,000,000 |
| 20,000,000,000 | 189,000,000 |
| 25,000,000,000 | 235,000,000 |
| 50,000,000,000 | 489,000,000 |
| 75,000,000,000 | 689,000,000 |
| 100,000,000,000 | 859,000,000 |
| 200,000,000,000 | 1,599,000,000 |

## Runtime and remaining acceptance

The backend's `interfaces/runtime-pin.json` still names `2c70883...`; `interfaces/sdk-pin.json` still identifies dev.4. Current evaluator, engine and journal-types crate versions remain 0.1.0; `ENGINE_VERSION == 1`. `handover/runtime-api.md:5` calls the imported runtime **implicit API 1**. Current P29c adds `Evaluator: Send` and breaking typed lifecycle calls (`phase_started(phase, &ChainView)` and Result-returning lifecycle methods) without the final P29i version constant/export. API 2 and later calendar API 3 are planned, not released here. The SDK does not depend on evaluator lifecycle APIs, so that drift is a backend handoff concern, not an order/journal wire change.

P30 explicitly defers P29d–i and P28b–d and deploys the frozen program. Do not mistake that demo scope for delivery or acceptance of the previously planned combined runtime/news SDK candidate. Conversely, that future combined candidate should not be described as already required by a changed purchase ABI: none was found.

At the state snapshot, S0–S5 are marked PASS, but these are **owner run-record results**, not suites rerun by this assessment. Two findings are recorded:

- `S4-ceilings` (medium): eight instruction shapes exceed older LiteSVM-calibrated ceilings. The retained `work-devnet/measure.md` records post_journal 186,294 CU and report_fail 214,226 CU; other affected methods are confirm_pass, create_market, create_ruleset, hold_account, unban_wallet and veto_pass. This needs reviewed cluster compute-budget guidance. Existing purchase plans request 400,000 CU; the recorded samples are open_account 92,486 and reset_account 117,890 CU, not exhaustive worst-case certification.
- `S5-mock-source` (low): source-255 mock proofs land on the localnet-feature chain build but the verifier reports ProofShape because it does not know that source. S5's broad PASS therefore does not mean every mock account is verifiable.

A1 pending finalization is `1793535634`: **1 November 2026, 12:20:34 UTC / 5:50:34 pm IST**. No successful delayed finalization/heartbeat settlement/payout receipt is present in this snapshot; an early finalize refusal is present. The 12-hour breach-lock-expiry continuation is also not established by this assessment. A queued future claim is not a paid payout.

**Exact missing owner handoff at 12:37 UTC:** `handover/devnet-deployment.json`, `handover/devnet-deployment.md`, `handover/devnet-demo.md`, and `handover/runtime-export-manifest.md` do not exist. `handover/devnet-rehearsal.md` still says devnet has not run, and `handover/audit/STATE.md` still lists deploy/day 1 as next. They lag the active external run record.

Before consumers accept this rehearsal deployment, the missing public handoff needs the reviewed source/build tuple and scratch replacements/features, IDs/genesis/admin-derived vault identity, artifact/IDL provenance, actual current config/market/mint/destination addresses, explicit runtime compatibility choice, compute findings/disposition, and pending-versus-complete day-two/demo evidence. The P30 manifest prompt already requires most of this. No new candidate was pinned or accepted here.

The independent RPC queries were limited to genesis and finalized program/config/state/mint accounts and ProgramData. A subsequent attempt to retrieve the example transaction via `getTransaction` returned RPC **429** and was stopped; purchase/reset signatures and compute results above remain owner-record evidence, not independently replayed transaction receipts. No wallet keys, keypair files, credentials or private configuration were read.

Final Git-status observation: while this assessment ran, the active owner worktree acquired uncommitted changes in `tools/devnet-rehearsal/src/ix.rs` and `tools/devnet-rehearsal/src/vaultview.rs`. They were left untouched and were not reviewed as an accepted candidate. The source comparison above is against committed HEAD, with the immutable SDK-manifest file checks stated separately; it does not certify those in-progress tool edits. Vault and shared worktrees remain clean.
