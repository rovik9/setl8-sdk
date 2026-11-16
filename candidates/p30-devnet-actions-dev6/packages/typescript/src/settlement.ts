import { PublicKey, ComputeBudgetProgram } from "@solana/web3.js";
import { type DevelopmentConfig } from "./config.js";
import { type UnsignedInstructionPlan, deriveWalletProfile, deriveSectorConfig, deriveSectorAuthority, deriveProductRegistry, deriveVaultTraderState } from "./lifecycle.js";
import { deriveTradingAccount, deriveEventAuthority } from "./lev.js";
import { deriveVaultState, type VaultBuildProfile } from "./purchase.js";
import { derivePayoutClaim, derivePayoutTally, deriveAssociatedTokenAccount } from "./vault.js";
import { buildFinalizePassInstruction } from "./bindings-lev.js";
import { buildSettleClaimsInstruction, type VaultState } from "./bindings-vault.js";
import { lifecycleProtocol } from "./lifecycle-generated.js";

export interface FinalizePassInput { payer: PublicKey; trader: PublicKey; challengeId: bigint; nextRequestId: bigint; vaultBuildProfile: VaultBuildProfile; }
export function buildFinalizePassPlan(config: DevelopmentConfig, input: FinalizePassInput): UnsignedInstructionPlan {
  const traderState = deriveVaultTraderState(config, input.trader, input.challengeId)[0];
  const instruction = buildFinalizePassInstruction(config, {
    payer: input.payer, tradingAccount: deriveTradingAccount(config, input.trader, input.challengeId)[0], config: deriveSectorConfig(config)[0],
    payoutTally: derivePayoutTally(config.levProgramId)[0], wallet: deriveWalletProfile(config, input.trader)[0], sectorAuthority: deriveSectorAuthority(config)[0],
    vaultProgram: config.vaultProgramId, productRegistry: deriveProductRegistry(config)[0], vaultTraderState: traderState,
    vaultState: deriveVaultState(config, input.vaultBuildProfile)[0], payoutClaim: derivePayoutClaim(config, traderState, input.nextRequestId)[0],
    systemProgram: new PublicKey("11111111111111111111111111111111"), eventAuthority: deriveEventAuthority(config)[0], program: config.levProgramId,
  }, {});
  const computeUnitLimit = lifecycleProtocol.releaseAccountCuLimit;
  return { instructions: [ComputeBudgetProgram.setComputeUnitLimit({ units: computeUnitLimit }), instruction], requiredSigners: [input.payer], computeUnitLimit };
}
export interface SettlementClaim { address: PublicKey; traderWallet: PublicKey; }
export function buildSettleClaimsPlan(config: DevelopmentConfig, profile: VaultBuildProfile, caller: PublicKey, state: VaultState, claims: readonly SettlementClaim[]): UnsignedInstructionPlan {
  if (claims.length < 1 || claims.length > 6 || new Set(claims.map(claim => claim.address.toBase58())).size !== claims.length) throw new Error("Expected one to six distinct claims");
  const instruction = buildSettleClaimsInstruction(config, { caller, vaultState: deriveVaultState(config, profile)[0], usdcMint: state.usdcMint, usdtMint: state.usdtMint, usdcPool: state.usdcPool, usdtPool: state.usdtPool, tokenProgram: new PublicKey("TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA") }, {}, { remainingAccounts: claims.flatMap(claim => [claim.address, deriveAssociatedTokenAccount(claim.traderWallet, state.usdcMint)[0], deriveAssociatedTokenAccount(claim.traderWallet, state.usdtMint)[0]].map(pubkey => ({ pubkey, isSigner: false, isWritable: true }))) });
  return { instructions: [ComputeBudgetProgram.setComputeUnitLimit({ units: 400000 }), instruction], requiredSigners: [caller], computeUnitLimit: 400000 };
}
