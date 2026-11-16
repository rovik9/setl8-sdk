# Setl8 shared SDK — isolated P30 action/history candidate 0.1.0-dev.6

This directory is an **experimental candidate awaiting Origin review**, profile `p30-devnet-actions-2026-11-02-v1`. Rust `p30_actions` and TypeScript `p30Actions` add 13 one-account unsigned actions, claim/tally/BTC readers and evidence-bound settlement history. See [action/history usage](docs/P30_ACTIONS_USAGE.md) and `compatibility/p30-actions-candidate.json`. Initial operational consumer scope is post_journal only; other actions require separate gates. No consumer is repinned and no signing/submission authority is added.

The unchanged dev.5 base descriptor and historical candidate manifest preserve the earlier bounded purchase/read profile `p30-devnet-2026-10-31-v1`; its interfaces and [usage](docs/P30_DEVNET_USAGE.md) remain available. That historical manifest is not the current source hash list. Dev.6 provenance is separate. Archived A1 settlement evidence is actual public chain history; synthetic action fixtures are clearly separate and must never be submitted.

The accepted compatibility manifest below remains byte-identical and describes the historical **dev.4** ABI source/fixtures. It is intentionally not relabeled as deployed compatibility. This candidate has separately versioned Cargo/npm metadata and a separate candidate evidence manifest. The parent SDK and dev.4 archive remain unchanged.

## Historical accepted dev.4 source coverage

Version **0.1.0-dev.4**, interface **setl8-sdk-dev-v1**. All **43/43 current instructions** have source-checked typed explicit-account builders and argument decoders in Rust and TypeScript. All five lev Anchor account types, all six vault account types, the raw shared payout tally, all 24 lev CPI events and 156 custom errors are decoded. Both languages compile unsigned legacy/v0 messages. Specialized PDA/budget plans cover trader, journal, finalization and settlement paths. This is source compatibility coverage, not deployed-chain, evaluator-correctness or live-wallet certification. See `docs/BINDINGS.md`, `docs/INTEGRATION.md` and `docs/ORIGIN_REPORT_M4.md`.

The workspace contains a Rust crate (`crates/setl8-sdk`) and an ESM TypeScript/browser package (`packages/typescript`, `@setl8/sdk`). `compatibility/manifest.json` pins source commits, inspected-file hashes, available IDL hashes and immutable fixtures. `compatibility/inventory.json` inventories every current lev and vault instruction, its arguments, declared account ordering, handler authority category, and implementation status.

## Run

Prerequisites: Rust **1.94.0**, Node **22.23.2**, npm **10.9.8**, Python **3.11+**. Build dependencies are recorded in Cargo.lock and package-lock.json; no source folder outside this repository is required after checkout.

```sh
npm ci --ignore-scripts
npm run check
```

The gate checks snapshot hashes, source/IDL layouts, generated bindings, **115 Rust tests** (including the unchanged journal crate's 80 tests), **43 TypeScript groups**, 577 order cases, 70 lifecycle cases, 24 extended cases, 2,435 journal codec cases, 516 full-instruction cases and 108 vault records. Another 344 legacy/v0 cases compare resolved message semantics and packet sizes across the official Rust/JS compilers; their account-key ordering can legitimately produce different bytes. Canonical order, argument, event and proof bytes do match exactly. Browser smoke runs the browser-target bundle without Node globals. SDK format/clippy checks preserve vendored source. `python3 tools/ci.py` also checks package contents and deterministic source archives; the pinned GitHub workflow is configured but has not run remotely. No validator, RPC request, signature or contract build is involved.

To compare this accepted snapshot with the current read-only upstream folders:

```sh
python3 tools/evidence.py check \
  --lev /path/to/setl8-lev-trading \
  --vault /path/to/setl8-vault \
  --shared /path/to/setl8-shared-interfaces
```

## Orders and wallet signing

```ts
import { IntentKind, encodeOrder, signingMessage, orderToTransport } from "@setl8/sdk";

const order = {
  kind: IntentKind.Limit,
  market: 2,
  side: 0 as const,
  qty: 1000000n,
  priceE12: 1000000000000n,
  slE12: 0n,
  tpE12: 0n,
  targetNonce: 0,
  clientTime: 1791813600n,
};
const bytes = encodeOrder(order);
const account = new Uint8Array(32).fill(7);
const message = signingMessage(account, 1, bytes);
const transport = JSON.stringify(orderToTransport(order));
```

`message` is the exact **93-byte** payload to give the trader wallet's raw ed25519 message-signing API. The 32-byte account input is the **TradingAccount PDA**, not the wallet. The wallet must not add a text prefix or encode the bytes as a different message. The SDK constructs bytes; it never signs, handles private keys, submits, checks order eligibility, or allocates unique nonces. Nonces must be unique per account, and zero is reserved. The example account and values are test data, not a valid trade recommendation.

Rust exposes corresponding `OrderIntent`, `IntentKind`, `encode_order`, `decode_order`, and `signing_message` functions. Rust uses `u16`, `u32`, `u64`, and `i64`; TypeScript uses checked safe integers for fields up to 32 bits and **bigint** for all 64-bit fields. JSON transport uses decimal strings for 64-bit values. Passing a JavaScript Number, overflow, fractional value, unknown enum, invalid side, wrong byte length, or noncanonical decimal string fails explicitly. Codec validation covers wire shape, not trading rules; zero quantity and unused order fields retain the canonical source behavior.

The order wire table is kind u8 @0, market u16 @1, side u8 @3, qty u64 @4, price_e12 u64 @12, sl_e12 u64 @20, tp_e12 u64 @28, target_nonce u32 @36, client_time i64 @40, all little-endian. Quantity scale is 1e6; price scale is 1e12; money elsewhere is micro-USD. Signing concatenates `SL8LEV|`, account[32], `|`, nonce u32 LE, `|`, order[48].

## Original cancellation path

`createDevelopmentConfig` / `DevelopmentConfig::new` require an explicit interface ID, localnet cluster label, nonzero 32-byte genesis hash, and the source-pinned lev/vault program IDs. There are no default deployment IDs. Unknown IDs, deployed cluster names, and unsupported interface revisions are rejected. This milestone supports the inspected localnet identities only. The caller obtains the genesis hash independently and verifies its RPC connection; these pure functions do not attest that a chain has those programs, and genesis identity is not added to either protocol payload.

`buildCancelPass(config, traderPublicKey, challengeIdBigInt)` / `build_cancel_pass` derive the TradingAccount and event-authority PDAs and return an **unsigned instruction**, with precisely:

| Position | Account | Signer | Writable |
| --- | --- | --- | --- |
| 0 | trader | yes | no |
| 1 | TradingAccount PDA: `["acct", trader, challenge_id u64 LE]` | no | yes |
| 2 | event authority PDA: `["__event_authority"]` | no | no |
| 3 | lev program | no | no |

Data is the 8-byte `cancel_pass` discriminator `88a270030be07897`; there are no arguments. The source enforces account ownership, pending-request state and the cancellation delay. The SDK does not decide whether cancellation is presently allowed. Callers supply fee payer, blockhash, compute budget and format to `compileUnsignedTransaction`; signatures and submission remain outside this library.

`decodePassCancelledCpi(config, emittingProgram, innerInstructionData)` / `decode_pass_cancelled_cpi` require the actual emitter program and full decoded instruction bytes. They accept exactly 57 bytes: Anchor CPI tag[8], PassCancelled discriminator[8], account[32], phase u8, time i64 LE. RPC base58/base64 conversion and failed-transaction filtering belong to the caller. Feed this decoder **inner-instruction data**, not text logs or base64 strings. It decodes structure; it cannot authenticate supplied bytes or replace the signer's inspection of a full transaction and lookup-table contents.

## Evidence and scope

Rust delegates encoding to the unchanged upstream codec snapshot at `crates/setl8-sdk/vendor/codec.rs`. TypeScript is independently implemented. Shared discriminators and identity constants are generated by `python3 tools/evidence.py generate` from pinned IDLs and checked for drift. Tests compare all 17 signed order vectors in the 11 upstream golden scenarios, verify their existing ed25519 signatures, compare against independently packed Python byte layouts, and exercise all six order kinds, signed boundaries and malformed input. No alternate engine, drawdown, fee, netting, phase or payout logic is implemented.

The original full scenarios are preserved as evidence, but **SDK tests do not replay the trading engine, reproduce all scenario batches, or claim to pass all 2,645 upstream engine vectors**. The Rust snapshot's existing seven codec tests also run. See `docs/STATUS.md` for exact checks and remaining work, and `docs/COMPATIBILITY.md` for refresh/release rules and upstream requirements.

## Account reading and trader lifecycle (original milestone 2 increment)

Milestone 2 adds `decodeTradingAccount` / `decode_trading_account` and `decodeWalletProfile` / `decode_wallet_profile`. They check owner, exact layout/discriminator, canonical PDA identity and bump, plus malformed flags and unknown status/pass-state bytes. Every 64-bit value stays exact; returned hash/padding arrays do not alias input storage. Source-confirmed violation pass state 3 is accepted.

New unsigned builders are `buildRequestAdvance`, `buildReleaseAccount`, `buildCloseAccount` and their Rust equivalents. `buildReleaseAccountPlan` / `build_release_account_plan` is the preferred activity path: it includes the **documented 400,000-unit compute limit** before the release instruction. The raw builder omits the budget for callers doing custom assembly; it is their responsibility to preserve that requirement. `decodePassRequestedCpi` and `decodeAccountAbandonedCpi` add complete inner-instruction event decoding. Wallet/config/sector-authority/product-registry/vault-trader-state PDA helpers are also exported.

The generated lifecycle structs/readers are checked against immutable source, the IDL and the source's explicit TradingAccount offset table. No new dependency was introduced. The original 17 signed upstream orders remain unchanged; the added 70 lifecycle cases are explicitly **SDK synthetic fixtures**, independently packed with Python rather than claimed as upstream or on-chain vectors.

Read `docs/LIFECYCLE.md` for the original application flow and `docs/BINDINGS.md` for current full instruction/state coverage, admin signer modes, vault padding and Rust message compilation. Previous milestones and reports remain preserved for history.
