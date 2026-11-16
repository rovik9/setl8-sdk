# Reading an account and preparing a lifecycle action

This milestone connects two parts the application needs: reading an existing challenge and preparing the trader's on-chain actions. It supports the source-pinned **localnet** profile only. It does not connect to a public cluster, establish deployed compatibility, or send a transaction.

## The two accounts

**TradingAccount** is one purchased challenge. Its stored fields include the trader, challenge ID, synthetic balance, phase, journal sequence/hash and pending-pass state. Its 207-byte layout is separate from a wallet's real token balance. `b` is a synthetic balance in micro-USD, not spendable USDC.

**WalletProfile** tracks wallet-wide counters: the next challenge ID, active and held counts, and the banned flag. Its 56-byte layout is not a second challenge balance.

The SDK checks the supplied program owner, exact size, account discriminator, derived address and stored PDA bump before returning either type. It also rejects malformed boolean flags and unknown trading-account status/pass-state values. The check uses the trader/challenge identity stored inside the account; an application must additionally compare `state.trader` with the connected wallet it intends to act for. RPC connection/genesis verification and source authenticity remain the caller's responsibilities.

## What the actions do

| Action | SDK builder | Contract behavior |
| --- | --- | --- |
| Request advancement | buildRequestAdvance / build_request_advance | Asks for phase advancement; after its checks, records a pending pass request. Moves no money. |
| Withdraw an unanswered request | buildCancelPass / build_cancel_pass | Cancels a pending request after the contract's waiting period. |
| Refresh activity/check abandonment | buildReleaseAccountPlan / build_release_account_plan | Includes the documented 400,000-unit compute budget, then release_account. Refreshes activity when appropriate, or records abandonment learned from the vault. It does not close the account. |
| Recover rent from an ended challenge | buildCloseAccount / build_close_account | Returns account rent to the trader only when the contract permits closure, including its terminal-state waiting period and hold checks. |

These builders encode requests. A successfully constructed instruction does **not** mean the action is currently eligible. The contracts evaluate current state and timing; the SDK does not duplicate those rules.

## Application flow

1. The application obtains the connected wallet's **public key**, independently checks the configured cluster/genesis, and selects an explicitly verified interface profile.
2. The application derives the TradingAccount address from wallet + challenge ID and reads that address through its own RPC layer. A missing account is handled there.
3. It passes the RPC address, owner and binary data to `decodeTradingAccount`. The SDK returns exact typed values; it performs no network request itself.
4. For an eligible user action, it builds the relevant instruction or release plan. It then selects the fee payer, adds a recent blockhash, assembles and inspects the full transaction, and requests the required signatures through the separate wallet/signer flow.
5. After submission by the application's transaction layer, the application checks transaction success and reads state or inner-instruction events. A request event is not a token settlement receipt.

The instruction plan's `requiredSigners` lists instruction-level signers: the trader. If the caller selects a different fee payer, that payer must also sign the final message. The plan has no blockhash, payer, signatures, priority-fee instruction or lookup-table selection. Do not append another compute-limit instruction to a release plan; it already contains one. The raw `buildReleaseAccount` function remains available for custom assembly, but the caller must preserve its explicit compute requirement. This does not implement journal transaction construction or its separate evaluator-supplied compute model.

## TypeScript example

```ts
import {
  PublicKey,
  createDevelopmentConfig,
  deriveTradingAccount,
  decodeTradingAccount,
  buildRequestAdvance,
  buildReleaseAccountPlan,
  protocol,
} from "@setl8/sdk";

const config = createDevelopmentConfig({
  interfaceId: protocol.interfaceId,
  cluster: "localnet",
  genesisHash: verifiedLocalGenesisHashBytes,
  levProgramId: new PublicKey(protocol.levProgramId),
  vaultProgramId: new PublicKey(protocol.vaultProgramId),
});

const [address] = deriveTradingAccount(config, connectedWalletPublicKey, challengeId);
const state = decodeTradingAccount(config, address, accountInfo.owner, accountInfo.data);
if (!state.trader.equals(connectedWalletPublicKey)) {
  throw new Error("This challenge belongs to another wallet");
}
const request = buildRequestAdvance(config, state.trader, state.challengeId);
const activityPlan = buildReleaseAccountPlan(config, state.trader, state.challengeId);
```

The external names above are supplied by the application: a verified local genesis hash, a public wallet key, a bigint challenge ID, and the RPC account result. `request` and `activityPlan` are **alternative actions**, not instructions to blindly submit together. The example performs no submission or signing. Account data is already binary; base64 RPC transport must be decoded by the caller first.

Rust exposes the same flow through `DevelopmentConfig`, `derive_trading_account`, `decode_trading_account`, `build_request_advance` and `build_release_account_plan`.

## Reading numbers and state correctly

- All u64/i64 fields return **bigint** in TypeScript, including IDs, money, counters and timestamps. Keep them as bigint for arithmetic. For JSON, explicitly transport them as decimal strings; ordinary `JSON.stringify` rejects bigint rather than silently rounding it. Rust retains the source's integer types.
- Raw source flag bytes remain numbers/u8, validated as 0 or 1. Reserved WalletProfile padding is preserved without assuming it is zero. Decoded hash/padding arrays own their storage, including when input is a Node Buffer.
- `passPending == 3` is the legitimate violation-failed marker from current source, even though the old field comment lists only 0–2. Do not label it “unknown” or treat it as an ordinary pending payout.
- `passRequestedAt` is reused as reset time on terminal records, and `passProposedAt` is reused as terminal time. They are the exact stored fields; the application must interpret them with status rather than always labeling them as pending-pass dates.
- A decoded account is not an eligibility calculation. Logical combinations of size, balance, phase, flags and counters are not re-evaluated by this binding. Known wire/status values and account identity are checked, while trading and lifecycle decisions remain canonical contract/evaluator work.

## Events and evidence

`decodePassRequestedCpi` reads all fields of the 113-byte PassRequested instruction, including amount, balance, sequence and journal hash. `decodeAccountAbandonedCpi` reads the 88-byte abandonment event. Both require the correct emitting program, full Anchor event-CPI prefix, correct event discriminator and exact length. The original PassCancelled decoder is retained. Filter failed transactions and resolve the actual inner-instruction program ID before calling them.

The Rust and TypeScript structs/field readers are generated from IDL definitions only after comparing them with unchanged Rust source. The TradingAccount offsets also match the source's explicit 28-field offset test. Instruction account order and signer/writable flags are checked against source declarations, including Anchor's appended event accounts. Vault PDA seeds are checked against its record_activity source and seed exports.

The lifecycle test corpus contains **70 SDK-generated synthetic cases**, packed independently with Python struct layouts, plus a web3 PDA oracle that does not import the SDK. It is clearly separate from the original 17 upstream signed-order vectors. It is not a recording of chain behavior. It exercises 280 decoded records, 210 instruction comparisons, 490 PDA comparisons and 70 budget plans across both languages.
