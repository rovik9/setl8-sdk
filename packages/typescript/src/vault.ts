import { PublicKey } from "@solana/web3.js";
import { type DevelopmentConfig, validateDevelopmentConfig } from "./config.js";
import { Reader, DecodeError } from "./wire.js";
import { deriveVaultState, type VaultBuildProfile } from "./purchase.js";
import * as types from "./bindings-vault.js";
import { vaultDiscriminators } from "./vault-discriminators.js";

const text = (value: string) => new TextEncoder().encode(value);
function integer(value: bigint): Uint8Array {
  if (typeof value !== "bigint" || value < 0n || value > (1n << 64n) - 1n) throw new RangeError("Expected u64 bigint");
  const bytes = new Uint8Array(8); new DataView(bytes.buffer).setBigUint64(0, value, true); return bytes;
}
function derive(config: DevelopmentConfig, seeds: Uint8Array[]): [PublicKey, number] { validateDevelopmentConfig(config); return PublicKey.findProgramAddressSync(seeds, config.vaultProgramId); }
export function deriveProductRegistryFor(config: DevelopmentConfig, product: PublicKey): [PublicKey, number] { return derive(config, [text("product_registry"), product.toBytes()]); }
export function deriveTraderStateFor(config: DevelopmentConfig, product: PublicKey, trader: PublicKey, challenge: bigint): [PublicKey, number] { return derive(config, [text("trader_state"), product.toBytes(), trader.toBytes(), integer(challenge)]); }
export function derivePayoutClaim(config: DevelopmentConfig, traderState: PublicKey, request: bigint): [PublicKey, number] { return derive(config, [text("payout_claim"), traderState.toBytes(), integer(request)]); }
export function deriveBondPosition(config: DevelopmentConfig, depositor: PublicKey, index: bigint): [PublicKey, number] { return derive(config, [text("bond"), depositor.toBytes(), integer(index)]); }
export function deriveBondCapTracker(config: DevelopmentConfig, depositor: PublicKey): [PublicKey, number] { return derive(config, [text("bond_cap"), depositor.toBytes()]); }
export function deriveBondClaim(config: DevelopmentConfig, depositor: PublicKey, index: bigint): [PublicKey, number] { return derive(config, [text("bond_claim"), depositor.toBytes(), integer(index)]); }
export function derivePayoutTally(product: PublicKey): [PublicKey, number] { return PublicKey.findProgramAddressSync([text("payout_tally")], product); }
export function deriveAssociatedTokenAccount(wallet: PublicKey, mint: PublicKey): [PublicKey, number] {
  return PublicKey.findProgramAddressSync([wallet.toBytes(), new PublicKey("TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA").toBytes(), mint.toBytes()], new PublicKey("ATokenGPvbdGVxr1b2hvZbsiqW5xWH25efTNsLJA8knL"));
}

export type VaultAccount = { kind: "ProductRegistry"; value: types.ProductRegistry } | { kind: "TraderState"; value: types.TraderState } | { kind: "VaultState"; value: types.VaultState } | { kind: "PayoutClaim"; value: types.PayoutClaim } | { kind: "BondPosition"; value: types.BondPosition } | { kind: "BondCapTracker"; value: types.BondCapTracker };

export function decodeVaultAccount(config: DevelopmentConfig, profile: VaultBuildProfile, address: PublicKey, owner: PublicKey, data: Uint8Array): VaultAccount {
  validateDevelopmentConfig(config);
  if (!owner.equals(config.vaultProgramId)) throw new DecodeError("WrongOwner");
  const reader = new Reader(data); const discriminator = reader.take(8);
  const matches = (name: keyof typeof vaultDiscriminators) => vaultDiscriminators[name].every((byte, index) => discriminator[index] === byte);
  let result: VaultAccount, expected: [PublicKey, number], bump: number, length: number;
  if (matches("ProductRegistry")) {
    const value = types.readProductRegistry(reader);
    if (value.resetPriceBps.length > 8 || value.pauseReason > 2) throw new DecodeError("InvalidValue");
    result = { kind: "ProductRegistry", value }; expected = deriveProductRegistryFor(config, value.productProgramId); bump = value.bump; length = 621;
  } else if (matches("TraderState")) {
    const value = types.readTraderState(reader); result = { kind: "TraderState", value }; expected = deriveTraderStateFor(config, value.productProgramId, value.traderWallet, value.challengeId); bump = value.bump; length = 115;
  } else if (matches("VaultState")) {
    const value = types.readVaultState(reader); result = { kind: "VaultState", value }; expected = deriveVaultState(config, profile); bump = value.bump; length = 290;
  } else if (matches("PayoutClaim")) {
    const value = types.readPayoutClaim(reader);
    if (value.kind !== 0 && value.kind !== 1) throw new DecodeError("InvalidValue");
    result = { kind: "PayoutClaim", value }; expected = value.kind === 0 ? derivePayoutClaim(config, value.traderState, value.requestId) : deriveBondClaim(config, value.traderWallet, value.requestId); bump = value.bump; length = 138;
  } else if (matches("BondPosition")) {
    const value = types.readBondPosition(reader); result = { kind: "BondPosition", value }; expected = deriveBondPosition(config, value.depositor, value.depositIndex); bump = value.bump; length = 100;
  } else if (matches("BondCapTracker")) {
    const value = types.readBondCapTracker(reader); result = { kind: "BondCapTracker", value }; expected = deriveBondCapTracker(config, value.depositor); bump = value.bump; length = 57;
  } else throw new DecodeError("InvalidDiscriminator");
  if (data.length !== length) throw new DecodeError("InvalidLength");
  if (result.kind !== "ProductRegistry") reader.finish();
  if (!address.equals(expected[0])) throw new DecodeError("InvalidAddress");
  if (bump !== expected[1]) throw new DecodeError("InvalidBump");
  return result;
}

export interface PayoutTally { requestedCount: bigint; requestedTotal: bigint; }
export function decodePayoutTally(product: PublicKey, address: PublicKey, owner: PublicKey, data: Uint8Array): PayoutTally {
  if (!owner.equals(product)) throw new DecodeError("WrongOwner");
  if (!address.equals(derivePayoutTally(product)[0])) throw new DecodeError("InvalidAddress");
  const reader = new Reader(data);
  if (!reader.matches([83,76,56,84,65,76,76,89])) throw new DecodeError("InvalidDiscriminator");
  if (reader.u8() !== 1) throw new DecodeError("InvalidValue");
  return { requestedCount: reader.u64(), requestedTotal: reader.u64() };
}
export function decodeActivityOutcome(config: DevelopmentConfig, program: PublicKey, data: Uint8Array): "Recorded" | "Throttled" | "Abandoned" {
  validateDevelopmentConfig(config);
  if (!program.equals(config.vaultProgramId)) throw new DecodeError("WrongOwner");
  if (!(data instanceof Uint8Array) || data.length !== 1) throw new DecodeError("InvalidLength");
  switch (data[0]) { case 0: return "Recorded"; case 1: return "Throttled"; case 2: return "Abandoned"; default: throw new DecodeError("InvalidValue"); }
}
export function decodePayoutOutcome(config: DevelopmentConfig, program: PublicKey, data: Uint8Array): "Paid" | "Abandoned" {
  validateDevelopmentConfig(config);
  if (!program.equals(config.vaultProgramId)) throw new DecodeError("WrongOwner");
  if (!(data instanceof Uint8Array) || data.length !== 1) throw new DecodeError("InvalidLength");
  switch (data[0]) { case 0: return "Paid"; case 1: return "Abandoned"; default: throw new DecodeError("InvalidValue"); }
}
