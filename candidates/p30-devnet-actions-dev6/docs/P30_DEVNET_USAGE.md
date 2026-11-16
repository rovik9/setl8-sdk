# Experimental P30 devnet candidate — 0.1.0-dev.5

This isolated candidate adds purchase preparation and checked account reads for profile `p30-devnet-2026-10-31-v1`. It is awaiting Origin review. The accepted parent SDK remains dev.4; the historical compatibility manifest, its 167 immutable fixtures and vendor snapshots are unchanged. No consumer is repinned.

The public descriptor has schema version 1. All fields are strings and all values must exactly match the reviewed tuple. [Descriptor](../compatibility/p30-descriptor.json), [JSON Schema](../compatibility/p30-descriptor.schema.json) and [candidate evidence](../compatibility/p30-candidate.json) are separate from the historical manifest. Unknown/missing fields, altered hashes/IDs/admins/mints, getters and production identities are refused. The library contains the minimal public comparison tuple; it does not load the owner's whole handoff, evaluator object, key paths, environment files or RPC credentials.

## Actual API

TypeScript exports the namespace `p30Devnet`; Rust exports `setl8_sdk::p30_devnet`. The context is independent of DevelopmentConfig. Existing localnet constructors still reject the P30 IDs and devnet cluster.

| Purpose | TypeScript | Rust |
|---|---|---|
| Reviewed public descriptor copy | `reviewedDescriptor()` | `reviewed_descriptor()` |
| Validate the exact descriptor | `new Context(descriptor)` | `Context::new(&descriptor)` |
| Derive owned records | `wallet`, `tradingAccount`, `traderState` | `wallet`, `trading_account`, `trader_state` |
| Derive singleton/payment identities | `config`, `ruleset`, `registry`, `vaultState`, `pool`, `mint`, `tokenAccount`, `sectorAuthority`, `eventAuthority` | corresponding snake_case methods |
| Unsigned purchase instruction/plan | `buildOpenAccount`, `buildOpenAccountPlan` | `build_open_account`, `build_open_account_plan` |
| Check exact instruction metas and data | `validatePurchaseInstruction` | `validate_purchase_instruction` |
| Compile unsigned legacy purchase | `compilePurchase` | `compile_purchase` |
| Read seven account types | `decodeWalletProfile`, `decodeTradingAccount`, `decodeSectorConfig`, `decodeRuleSet`, `decodeProductRegistry`, `decodeTraderState`, `decodeVaultState` | corresponding snake_case; `decode_ruleset` |
| Correlate an Opened event-CPI receipt | `decodeOpenedReceipt` | `decode_opened_receipt` |

Purchase input is trader, exact u64 next challenge ID, tier index 0–9, and `"usdc" | "usdt"` / `TestMint::{Usdc,Usdt}`. Arbitrary mints, destinations, account metas and programs are not purchase parameters. Ruleset v1 and the exact rehearsal program/admin tuple are fixed. Vault state uses the actual custom admin pair, not dev.4's original default/localnet pair.

The builder derives all 20 instruction account metas using the accepted open_account ABI. Trader and payer are the same signer. Stablecoin source, vault SL8 destination and sector fee destination are the canonical classic-SPL associated token accounts for the selected test mint. **These token accounts must already exist and be initialized.** This candidate neither creates/funds them nor mints tokens. App admission must verify token-account owner/mint/initialized state from current RPC snapshots. This restriction is a narrower supported path than the contract's general token-account interface.

The plan contains a 400,000-CU budget instruction and open_account. The compiler takes the purchase input, caller-supplied blockhash and optional exact u64 priority fee; it compiles legacy only, adds its own budget instructions, reserves zero-filled signature slots and enforces the full 1,232-byte packet limit. Do not feed the already budgeted plan to another compiler that owns budget instructions. There is no lookup table, automatic fallback, signing or submission.

## TypeScript use

The example uses public data supplied by the application. It makes no network calls.

```ts
import { PublicKey, p30Devnet, journalGenesisHash } from "@setl8/sdk";

// descriptor is the application's reviewed public JSON, not the owner handoff object.
const ctx = new p30Devnet.Context(descriptor);
const wallet = ctx.decodeWalletProfile(
  walletSnapshot.address, walletSnapshot.owner, walletSnapshot.data,
);
const purchase: p30Devnet.PurchaseInput = {
  trader: connectedWalletPublicKey,
  nextChallengeId: wallet.nextChallengeId,
  tierIndex: selectedTier,
  mint: "usdc",
};
const instruction = ctx.buildOpenAccount(purchase);
ctx.validatePurchaseInstruction(purchase, instruction);
const unsigned = ctx.compilePurchase(purchase, admittedRecentBlockhash, 0n);
// unsigned.serializedMessage / unsigned.unsignedTransaction are unsigned bytes.
// The app decides whether and when to request wallet approval outside this SDK.

const expected: p30Devnet.ReceiptExpectation = {
  purchase,
  sizeS: admittedQuoteSizeMicroUsd,
  genesisHash: await journalGenesisHash(
    ctx.tradingAccount(purchase.trader, purchase.nextChallengeId)[0].toBytes(),
  ),
};
// Only after the app authenticated successful/finalized transaction and CPI origin:
const opened = ctx.decodeOpenedReceipt(
  authenticatedInnerInstructionProgram, eventCpiBytes, expected,
);
```

For a wallet without a profile, the app must distinguish a trustworthy not-found response from an RPC failure and use the first challenge ID according to the contract. This reader does not invent a wallet profile on failure. The app must also compare returned trader identity with the connected wallet; a valid account belonging to someone else is still someone else's account.

## Rust use

```rust
use setl8_sdk::p30_devnet::{Context, PurchaseInput, TestMint};

let ctx = Context::new(&application_public_descriptor)?;
let purchase = PurchaseInput {
    trader,
    next_challenge_id: wallet_profile.next_challenge_id,
    tier_index: selected_tier,
    mint: TestMint::Usdc,
};
let plan = ctx.build_open_account_plan(&purchase)?;
ctx.validate_purchase_instruction(&purchase, &plan.instructions[1])?;
let unsigned = ctx.compile_purchase(&purchase, admitted_blockhash_bytes, Some(0))?;
```

Descriptor is `BTreeMap<String, String>`; JSON parsing belongs to the caller. `reviewed_descriptor()` provides a copy of the exact supported tuple for comparison, not an RPC observation. ReceiptExpectation supplies purchase, exact quote size and canonical journal genesis hash. Returning an Opened object is correlation/decoding, not cryptographic or chain-finality verification.

## Admission and dashboard integration

A descriptor match proves only that the caller supplied this historical tuple. Its image hashes and slot are **not ongoing attestation**. Before enabling a wallet request, app/backend admission must independently refresh the devnet genesis, executable image identity, current config/ruleset/registry/vault and wallet/token snapshots, blockhash validity and quote. If the program image or reviewed identities changed, stop the P30 path and review a new profile. SDK readers validate the supplied owner/discriminator/exact length/PDA/bump and structural fields; they do not authenticate an RPC endpoint.

Quote/indexing/reconciliation remain app/backend responsibilities. At the observed state, the $30 base price has an additional `ceil(30_000_000 * 40 / 10_000) = 120_000` micro-token fee: 30.12 test tokens in total, before SOL rent/fees. The 6,500-bps vault split applies within the base price. These are observations of a configuration, not an SDK pricing engine or a guaranteed future quote.

On confirmation, correlate successful transaction signature/slot, Opened fields and subsequent account snapshots before adding the account to the owned-account dashboard. Handle a stale next-challenge ID, rejected wallet approval, blockhash expiry, confirmed-but-not-yet-indexed state, failed transaction and retry/reconciliation outside the library. Re-fetch state rather than blindly resubmitting an old purchase.

The seven readers preserve exact 64-bit fields. Registry padding is allowed only within its exact 621-byte allocation. Current config/ruleset version must remain 1; paused/held/failed data can be read for display without the SDK declaring eligibility. Market count 22 includes a rehearsal attack market; the 21-market launch list is not a live-market admission promise.

## Evidence and limits

The historical ABI pins remain lev `2c70883ac805f02844530cab5989a98f769ef73e`, vault `4ca958c7b958a3de2e07cc9060cf3a4a93060396`, shared `3b0580c47979387e03f11c280d93a5870c66cd3e`. Owner HEAD observed for handoff review was `dd0303c7aa6abd0a085cd3380ee9db2bba32c59b`; it is not an attested build commit. Descriptor records the three reviewed owner-artifact hashes and the previous finalized observation at slot 517136109, 31 October 2026 about 12:34:38 UTC. No source-to-build reproducibility attestation or fresh RPC admission is added.

The fixtures are explicitly synthetic: eight purchases, 56 account records and eight receipts, packed independently from immutable IDL/source layouts with an official Solana oracle that imports no SDK. They exercise integer boundaries and malformed data, not live economic validity. Rust/JS compilers may order account keys differently: packet semantics and size are compared, not universal byte equality. Wallet signatures must target the actual serialized message.

Day-two pass finalization and payout are still future evidence in the reviewed owner handoff. The JSON claim/funding/balance fields are null and demo steps 5–7 say not yet despite past-tense scenario prose. Earliest A1 finalization is 1 November 2026, 12:20:34 UTC / 17:50:34 IST. The candidate has no reset, payout, settlement, lifecycle, journal-posting, admin or live-runtime action API. The parent SDK's historical source-only exports remain historical; this context does not satisfy their DevelopmentConfig type/gate. The deferred runtime export, compute/verifier findings and production authority remain separate gates.

## Local verification and packaging

`npm run check:p30` builds and runs the scoped candidate tests, descriptor/provenance checks, reproducible synthetic-vector check and cross-language parity. `npm run check` adds the normal SDK regression gate. Neither contacts RPC, signs or submits. The browser smoke also runs the candidate without Node globals.

`python3 tools/p30_evidence.py check` verifies the candidate source hashes plus the unchanged accepted manifest and 167 fixtures. `snapshot` updates **only this unaccepted candidate's metadata** during implementation. It never modifies accepted compatibility evidence. `python3 tools/release.py --output work/release` creates a deterministic, correctly versioned source archive; npm packaging is local/private. Consumer adoption awaits Origin review.
