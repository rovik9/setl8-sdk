import { PublicKey } from "@solana/web3.js";
import { type DevelopmentConfig, validateDevelopmentConfig } from "./config.js";
import { extendedProtocol, readSectorConfig, readRuleSet, readMarket, readVaultState, type SectorConfig, type RuleSet, type Market, type VaultState } from "./extended-generated.js";
import { deriveRuleSet, deriveMarket, deriveVaultState, type VaultBuildProfile } from "./purchase.js";
import { deriveSectorConfig } from "./lifecycle.js";
import { DecodeError, Reader } from "./wire.js";

function header(config: DevelopmentConfig, owner: PublicKey, program: PublicKey, data: Uint8Array, length: number, discriminator: readonly number[]): Reader {
  validateDevelopmentConfig(config);
  if (!owner.equals(program)) throw new DecodeError("WrongOwner");
  const reader = new Reader(data);
  if (data.length !== length) throw new DecodeError("InvalidLength");
  if (!reader.matches(discriminator)) throw new DecodeError("InvalidDiscriminator");
  return reader;
}

function identity(address: PublicKey, bump: number, expected: [PublicKey, number]): void {
  if (!address.equals(expected[0])) throw new DecodeError("InvalidAddress");
  if (bump !== expected[1]) throw new DecodeError("InvalidBump");
}

export function decodeSectorConfig(config: DevelopmentConfig, address: PublicKey, owner: PublicKey, data: Uint8Array): SectorConfig {
  const reader = header(config, owner, config.levProgramId, data, 270, extendedProtocol.types.SectorConfig.discriminator);
  const value = readSectorConfig(reader);
  reader.finish();
  identity(address, value.bump, deriveSectorConfig(config));
  if (value.paused > 1 || !value.vaultProgram.equals(config.vaultProgramId)) throw new DecodeError("InvalidValue");
  return value;
}

export function decodeRuleSet(config: DevelopmentConfig, address: PublicKey, owner: PublicKey, data: Uint8Array): RuleSet {
  const reader = header(config, owner, config.levProgramId, data, 552, extendedProtocol.types.RuleSet.discriminator);
  const value = readRuleSet(reader);
  reader.finish();
  identity(address, value.bump, deriveRuleSet(config, value.version));
  if (value.tierCount < 1 || value.tierCount > 10 || value.ladderLen < 1 || value.ladderLen > 5) throw new DecodeError("InvalidValue");
  return value;
}

export function decodeMarket(config: DevelopmentConfig, address: PublicKey, owner: PublicKey, data: Uint8Array): Market {
  const reader = header(config, owner, config.levProgramId, data, 128, extendedProtocol.types.Market.discriminator);
  const value = readMarket(reader);
  reader.finish();
  identity(address, value.bump, deriveMarket(config, value.marketId));
  if (value.class > 7 || value.status > 2 || value.sessionCount > 6) throw new DecodeError("InvalidValue");
  return value;
}

export function decodeVaultState(config: DevelopmentConfig, profile: VaultBuildProfile, address: PublicKey, owner: PublicKey, data: Uint8Array): VaultState {
  const reader = header(config, owner, config.vaultProgramId, data, 290, extendedProtocol.types.VaultState.discriminator);
  const value = readVaultState(reader);
  reader.finish();
  identity(address, value.bump, deriveVaultState(config, profile));
  return value;
}
