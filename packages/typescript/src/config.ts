import { PublicKey } from "@solana/web3.js";
import { protocol } from "./generated.js";
import { checkedBytes } from "./order.js";

export interface DevelopmentConfig {
  readonly interfaceId: string;
  readonly cluster: "localnet";
  readonly genesisHash: Uint8Array;
  readonly levProgramId: PublicKey;
  readonly vaultProgramId: PublicKey;
}

export function validateDevelopmentConfig(config: DevelopmentConfig): void {
  checkedBytes(config.genesisHash, 32, "genesisHash");
  if (config.interfaceId !== protocol.interfaceId || config.cluster !== "localnet" || config.genesisHash.every(value => value === 0) ||
      !config.levProgramId.equals(new PublicKey(protocol.levProgramId)) || !config.vaultProgramId.equals(new PublicKey(protocol.vaultProgramId))) {
    throw new Error("Expected pinned development interface, localnet identity and source program IDs");
  }
}

export function createDevelopmentConfig(config: DevelopmentConfig): DevelopmentConfig {
  validateDevelopmentConfig(config);
  return Object.freeze({ ...config, genesisHash: new Uint8Array(config.genesisHash),
    levProgramId: new PublicKey(config.levProgramId.toBytes()), vaultProgramId: new PublicKey(config.vaultProgramId.toBytes()) });
}

