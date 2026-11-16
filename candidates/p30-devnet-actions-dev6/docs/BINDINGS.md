# Complete development binding surface: 0.1.0-dev.4

The SDK covers the accepted development source revisions, not a deployed binary. All 43 top-level lev/vault methods have typed explicit-account builders and argument decoders in both languages. These constructors encode and order accounts; they do not establish business eligibility, prove RPC authenticity, or authorize signing.

## Two construction levels

Existing convenience APIs derive addresses for trader and journal actions. New buildFinalizePassPlan/build_finalize_pass_plan derives the permissionless payout request path, including the tally and claim PDAs, with a 400,000-unit budget. buildSettleClaimsPlan/build_settle_claims_plan accepts one to six distinct claim addresses/wallets, derives their USDC/USDT ATA destinations, preserves writable claim/destination triples and adds the documented 400,000-unit budget. It constructs a call for the existing keeper; it is not a keeper service.

The complete explicit-account layer is exported as TypeScript `levBindings` and `vaultBindings`, and Rust modules `bindings_lev` and `bindings_vault`. Each instruction has:

- `buildFooBarInstruction` / `build_foo_bar_instruction`.
- `FooBarAccounts`, with every fixed account named and typed as PublicKey/Pubkey.
- `FooBarInstructionArgs`, containing the outer on-chain arguments. Empty argument structs are `{}`.
- A program-scoped `decodeInstruction` / `decode_instruction` dispatcher, returning the instruction variant and lossless arguments. This decoder does not inspect or authorize the complete transaction.

Arguments retain 64-bit values as Rust integers/TypeScript bigint. Numeric enum variants are represented as named Rust enums and TypeScript string unions in this explicit-account layer. Exact arrays, boolean values, nested records, bounded vectors, discriminators, fixed Token/System program IDs and trailing bytes are checked. Full binding vectors are bounded to 32 entries and byte-vector arguments to 8,192 bytes, larger than any supported 1,232-byte transaction; canonical journal decoding enforces its own stricter limits separately. Argument codecs are structural, so a decodable argument may still be rejected by a handler's business rules.

```ts
import {
  levBindings, deriveSectorConfig, deriveEventAuthority,
  type DevelopmentConfig, type SectorConfig,
} from "@setl8/sdk";

export function preparePause(
  config: DevelopmentConfig,
  decodedSector: SectorConfig,
) {
  return levBindings.buildSetPausedInstruction(config, {
    config: deriveSectorConfig(config)[0],
    adminA: decodedSector.adminA,
    adminB: decodedSector.adminB,
    eventAuthority: deriveEventAuthority(config)[0],
    program: config.levProgramId,
  }, { paused: true }, { adminApproval: "adminA" });
}
```

The source requires either stored admin for pause, create_market and update_market. It requires both for unpause and the other paired-admin methods. `adminApproval` / `AdminApproval` controls those instruction signer flags; default is both. Supplying one admin for a both-admin action fails locally. The on-chain handler still verifies that the actual keys match stored admins. init_config/init_vault and vault admin methods retain their declared two compiled-admin signers; callers supply keys matching the verified binary's build profile.

`BindingOptions.remainingAccounts` / `remaining_accounts` is supported only for journal methods and settle_claims. Journal entries are at most eight read-only nonsigners. Settlement requires one to six writable nonsigner triples. Other methods reject additional accounts. Consumers needing fewer manual address choices should use the existing derived-account plans and PDA helpers.

## Instruction families

| Program | Family | Methods |
| --- | --- | --- |
| Lev | Trader | open_account, reset_account, request_advance, cancel_pass, release_account, close_account |
| Lev | Evaluator | post_journal, report_fail, confirm_pass, reject_pass, hold_account, touch_activity |
| Lev | Permissionless | finalize_pass |
| Lev | Admin | init_config, create_ruleset, create_market, update_market, set_evaluator, set_limits, set_paused, ban_wallet, unban_wallet, veto_pass, release_hold, fail_for_violation |
| Vault | Sector CPI | deposit_fee, deposit_reset, record_activity, request_payout, flag_trader_failed |
| Vault | Depositor | deposit_bond, request_bond_payout |
| Vault | Permissionless | mark_abandoned, begin_heartbeat, settle_claims, finalize_heartbeat, reconcile_product |
| Vault | Admin | init_vault, register_product, update_product_config, pause_product, reactivate_product, admin_withdraw_marketing_funds |

Sector CPI instructions require a calling program's derived sector_authority to sign via invoke_signed. A wallet cannot produce that PDA signature. These builders are shared wire primitives for the sector interface, not an additional wallet trading route.

## Vault state and PDA helpers

decodeVaultAccount / vault::decode_vault_account dispatches ProductRegistry, TraderState, VaultState, PayoutClaim, BondPosition and BondCapTracker. Definitions come from source-checked IDL fields or, for the three omitted types, full checked Rust declarations. The decoder verifies vault ownership, discriminator, allocation size, canonical address/bump, known enums/flags and count bounds.

ProductRegistry allocates 621 bytes but serializes variable-length tier/reset vectors. Data after the serialized record can contain stale nonzero allocation padding; the decoder accepts that padding while requiring the correct total allocation size. It does not assume every field has a fixed offset. Other source account sizes are TraderState 115, VaultState 290, PayoutClaim 138, BondPosition 100 and BondCapTracker 57 bytes.

PayoutClaim kind 0 derives from trader_state/request_id; kind 1 derives from trader_wallet/deposit_index using bond_claim. Unknown kinds fail. Vault status enum numbering differs from lev status numbering: do not compare their raw bytes as if they were the same state machine.

New PDA helpers cover arbitrary registered product/trader state, payout claims, bond positions, bond cap trackers, bond claims, sector payout tally and classic-SPL associated token accounts. They complement the existing source-program config/ruleset/market/wallet/trading/event/authority/vault/pool helpers. Every integer seed is checked u64/u16 little-endian as appropriate.

decodePayoutTally / decode_payout_tally checks the sector owner and payout_tally PDA, SL8TALLY magic, version 1 and the first 25 bytes. Appended sector-specific bytes are allowed by the shared contract. decodeActivityOutcome and decodePayoutOutcome check the actual vault return-data program and exact one-byte shape. `Paid` continues to mean accepted and queued, never a token transfer.

## Native Rust messages

`setl8_sdk::transaction` exports LookupTableInput, UnsignedTransactionInput/Result, TransactionFormat, TransactionBuildError, decode_lookup_table, compile_unsigned_transaction and compile_evaluator_batch. Both compilers take explicit budgets, format, fee payer, blockhash and optional u64 priority fee, resolve caller-supplied lookup snapshots and measure the full unsigned packet with every signature slot reserved.

Rust uses pinned official solana-message 2.4.0 and address-lookup-table-interface 2.2.2 implementations. The original TypeScript compiler uses pinned web3.js 1.98.4. Rust sorts certain account keys; web3.js retains insertion order. Both produce valid messages with the same resolved accounts, privileges, instructions, payer, signer set and size. The 344-case comparison verifies those semantics. Only 54 cases are byte-identical. Never reuse a signature across differently serialized messages: sign and independently inspect the exact message being submitted. Canonical order-signing payloads, instruction arguments, journal records and hashes remain byte-identical across languages.

Lookup owner, raw layout, active status, extension observation slot and index bounds are checked. Tables observed at or before the extension slot are conservatively rejected. Rust additionally exposes an exact u64 slot input but supports the same safe-integer observation range as TypeScript. Neither implementation fetches or attests RPC data. Unsupported format, duplicate budgets/tables, unused v0 lookups and packets over 1,232 bytes fail.

## Integration boundaries

The backend passes canonical evaluator output through EvaluatorBatchInput: encoded JournalBatch, kind/reason, ascending market list, exact cu_limit and Legacy/V0Lookup. The SDK consumes those fields and does not reproduce the engine, evaluator decisions or recommended compute model. The canonical journal crate remains unchanged and vendored. No evaluator runtime is bundled, and no direct dependency on the unpublished evaluator crate is required for this transport boundary.

Use `npm run check` for the library gate or `python3 tools/ci.py` for install/check/package/archive validation. The pinned GitHub workflow is ready for the eventual remote; it has not been run on GitHub. Source snapshots and generated definitions are compared together. No current profile establishes devnet/mainnet compatibility or certifies real transaction execution.
