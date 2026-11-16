import { Buffer } from "buffer";
import { ComputeBudgetProgram, PublicKey, TransactionInstruction } from "@solana/web3.js";
import { lifecycleProtocol } from "./lifecycle-generated.js";
import type { UnsignedInstructionPlan } from "./lifecycle.js";
import { type DevelopmentConfig, validateDevelopmentConfig } from "./config.js";
import { extendedProtocol } from "./extended-generated.js";
import { deriveTradingAccount, deriveEventAuthority } from "./lev.js";
import { deriveWalletProfile, deriveSectorConfig, deriveSectorAuthority, deriveProductRegistry, deriveVaultTraderState } from "./lifecycle.js";

export type VaultBuildProfile = "default" | "localnet";

function u16(value: number): Uint8Array {
  if (!Number.isSafeInteger(value) || value < 0 || value > 65535) throw new RangeError("Expected u16");
  const bytes = new Uint8Array(2);
  new DataView(bytes.buffer).setUint16(0, value, true);
  return bytes;
}

export function deriveRuleSet(config: DevelopmentConfig, version: number): [PublicKey, number] {
  validateDevelopmentConfig(config);
  return PublicKey.findProgramAddressSync([new TextEncoder().encode("ruleset"), u16(version)], config.levProgramId);
}

export function deriveMarket(config: DevelopmentConfig, marketId: number): [PublicKey, number] {
  validateDevelopmentConfig(config);
  return PublicKey.findProgramAddressSync([new TextEncoder().encode("market"), u16(marketId)], config.levProgramId);
}

export function deriveVaultState(config: DevelopmentConfig, profile: VaultBuildProfile): [PublicKey, number] {
  validateDevelopmentConfig(config);
  if (profile !== "default" && profile !== "localnet") throw new Error("Explicit vault build profile required");
  const admins = extendedProtocol.vaultBuildProfiles[profile].map(key => new PublicKey(key).toBytes());
  return PublicKey.findProgramAddressSync([new TextEncoder().encode("vault_state"), ...admins], config.vaultProgramId);
}

export function deriveVaultPool(config: DevelopmentConfig, profile: VaultBuildProfile, mint: PublicKey): [PublicKey, number] {
  return PublicKey.findProgramAddressSync([new TextEncoder().encode("pool"), deriveVaultState(config, profile)[0].toBytes(), mint.toBytes()], config.vaultProgramId);
}

export interface PurchaseAccounts {
  trader: PublicKey;
  nextChallengeId: bigint;
  rulesetVersion: number;
  vaultBuildProfile: VaultBuildProfile;
  traderTokenAccount: PublicKey;
  mint: PublicKey;
  vaultSl8TokenAccount: PublicKey;
  feeTokenAccount: PublicKey;
}

function purchaseAccounts(config: DevelopmentConfig, input: PurchaseAccounts, previous?: bigint) {
  const slots: Record<string, PublicKey> = {
    trader: input.trader, payer: input.trader,
    config: deriveSectorConfig(config)[0], ruleset: deriveRuleSet(config, input.rulesetVersion)[0],
    wallet: deriveWalletProfile(config, input.trader)[0], trading_account: deriveTradingAccount(config, input.trader, input.nextChallengeId)[0],
    sector_authority: deriveSectorAuthority(config)[0], vault_program: config.vaultProgramId,
    product_registry: deriveProductRegistry(config)[0], vault_trader_state: deriveVaultTraderState(config, input.trader, input.nextChallengeId)[0],
    vault_state: deriveVaultState(config, input.vaultBuildProfile)[0], trader_token_account: input.traderTokenAccount, mint: input.mint,
    pool_token_account: deriveVaultPool(config, input.vaultBuildProfile, input.mint)[0], vault_sl8_token_account: input.vaultSl8TokenAccount,
    fee_token_account: input.feeTokenAccount, token_program: new PublicKey("TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA"),
    system_program: new PublicKey("11111111111111111111111111111111"), event_authority: deriveEventAuthority(config)[0], program: config.levProgramId,
  };
  if (previous !== undefined) {
    slots.prev_trading_account = deriveTradingAccount(config, input.trader, previous)[0];
    slots.prev_vault_trader_state = deriveVaultTraderState(config, input.trader, previous)[0];
  }
  const definition = previous === undefined ? extendedProtocol.instructions.open_account : extendedProtocol.instructions.reset_account;
  return definition.accounts.map(account => {
    const pubkey = slots[account.name];
    if (!pubkey) throw new Error(`Missing purchase account: ${account.name}`);
    return { pubkey, isSigner: "signer" in account && account.signer, isWritable: "writable" in account && account.writable };
  });
}

export function buildOpenAccount(config: DevelopmentConfig, accounts: PurchaseAccounts, tierIndex: number): TransactionInstruction {
  if (!Number.isSafeInteger(tierIndex) || tierIndex < 0 || tierIndex > 255) throw new RangeError("Expected u8 tier index");
  return new TransactionInstruction({ programId: config.levProgramId, keys: purchaseAccounts(config, accounts), data: Buffer.from([...extendedProtocol.instructions.open_account.discriminator, tierIndex]) });
}

export function buildResetAccount(config: DevelopmentConfig, accounts: PurchaseAccounts, previousChallengeId: bigint): TransactionInstruction {
  const keys = purchaseAccounts(config, accounts, previousChallengeId);
  const data = Buffer.alloc(16);
  data.set(extendedProtocol.instructions.reset_account.discriminator);
  data.writeBigUInt64LE(previousChallengeId, 8);
  return new TransactionInstruction({ programId: config.levProgramId, keys, data });
}

function purchasePlan(trader: PublicKey, instruction: TransactionInstruction): UnsignedInstructionPlan {
  const computeUnitLimit = lifecycleProtocol.releaseAccountCuLimit;
  return { instructions: [ComputeBudgetProgram.setComputeUnitLimit({ units: computeUnitLimit }), instruction], requiredSigners: [trader], computeUnitLimit };
}

export function buildOpenAccountPlan(config: DevelopmentConfig, accounts: PurchaseAccounts, tierIndex: number): UnsignedInstructionPlan {
  return purchasePlan(accounts.trader, buildOpenAccount(config, accounts, tierIndex));
}

export function buildResetAccountPlan(config: DevelopmentConfig, accounts: PurchaseAccounts, previousChallengeId: bigint): UnsignedInstructionPlan {
  return purchasePlan(accounts.trader, buildResetAccount(config, accounts, previousChallengeId));
}
