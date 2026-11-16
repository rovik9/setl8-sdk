import { Buffer } from "buffer";
import { ComputeBudgetProgram, PublicKey, TransactionInstruction } from "@solana/web3.js";
import { type DevelopmentConfig, validateDevelopmentConfig } from "./config.js";
import { deriveTradingAccount, deriveEventAuthority } from "./lev.js";
import { protocol } from "./generated.js";
import { lifecycleProtocol, readPassRequested, readAccountAbandoned, type PassRequested, type AccountAbandoned } from "./lifecycle-generated.js";
import { checkedBytes } from "./order.js";

export function deriveWalletProfile(config: DevelopmentConfig, trader: PublicKey): [PublicKey, number] {
  validateDevelopmentConfig(config);
  return PublicKey.findProgramAddressSync([new TextEncoder().encode("wallet"), trader.toBytes()], config.levProgramId);
}

export function deriveSectorConfig(config: DevelopmentConfig): [PublicKey, number] {
  validateDevelopmentConfig(config);
  return PublicKey.findProgramAddressSync([new TextEncoder().encode("config")], config.levProgramId);
}

export function deriveSectorAuthority(config: DevelopmentConfig): [PublicKey, number] {
  validateDevelopmentConfig(config);
  return PublicKey.findProgramAddressSync([new TextEncoder().encode("setl8_sector_authority")], config.levProgramId);
}

export function deriveProductRegistry(config: DevelopmentConfig): [PublicKey, number] {
  validateDevelopmentConfig(config);
  return PublicKey.findProgramAddressSync([new TextEncoder().encode("product_registry"), config.levProgramId.toBytes()], config.vaultProgramId);
}

export function deriveVaultTraderState(config: DevelopmentConfig, trader: PublicKey, challengeId: bigint): [PublicKey, number] {
  deriveTradingAccount(config, trader, challengeId);
  const challenge = new Uint8Array(8);
  new DataView(challenge.buffer).setBigUint64(0, challengeId, true);
  return PublicKey.findProgramAddressSync([new TextEncoder().encode("trader_state"), config.levProgramId.toBytes(), trader.toBytes(), challenge], config.vaultProgramId);
}

function activityAccounts(config: DevelopmentConfig, trader: PublicKey, challengeId: bigint) {
  return [
    { pubkey: trader, isSigner: true, isWritable: false },
    { pubkey: deriveTradingAccount(config, trader, challengeId)[0], isSigner: false, isWritable: true },
    { pubkey: deriveWalletProfile(config, trader)[0], isSigner: false, isWritable: true },
    { pubkey: deriveSectorConfig(config)[0], isSigner: false, isWritable: false },
    { pubkey: deriveSectorAuthority(config)[0], isSigner: false, isWritable: false },
    { pubkey: config.vaultProgramId, isSigner: false, isWritable: false },
    { pubkey: deriveProductRegistry(config)[0], isSigner: false, isWritable: false },
    { pubkey: deriveVaultTraderState(config, trader, challengeId)[0], isSigner: false, isWritable: true },
    { pubkey: deriveEventAuthority(config)[0], isSigner: false, isWritable: false },
    { pubkey: config.levProgramId, isSigner: false, isWritable: false },
  ];
}

export function buildRequestAdvance(config: DevelopmentConfig, trader: PublicKey, challengeId: bigint): TransactionInstruction {
  return new TransactionInstruction({ programId: config.levProgramId, keys: activityAccounts(config, trader, challengeId), data: Buffer.from(lifecycleProtocol.instructions.request_advance.discriminator) });
}

export function buildReleaseAccount(config: DevelopmentConfig, trader: PublicKey, challengeId: bigint): TransactionInstruction {
  return new TransactionInstruction({ programId: config.levProgramId, keys: activityAccounts(config, trader, challengeId), data: Buffer.from(lifecycleProtocol.instructions.release_account.discriminator) });
}

export function buildCloseAccount(config: DevelopmentConfig, trader: PublicKey, challengeId: bigint): TransactionInstruction {
  const [account] = deriveTradingAccount(config, trader, challengeId);
  return new TransactionInstruction({ programId: config.levProgramId,
    keys: [{ pubkey: trader, isSigner: true, isWritable: true }, { pubkey: account, isSigner: false, isWritable: true }],
    data: Buffer.from(lifecycleProtocol.instructions.close_account.discriminator) });
}

export interface UnsignedInstructionPlan {
  instructions: TransactionInstruction[];
  requiredSigners: PublicKey[];
  computeUnitLimit: number;
}

export function buildReleaseAccountPlan(config: DevelopmentConfig, trader: PublicKey, challengeId: bigint): UnsignedInstructionPlan {
  const instruction = buildReleaseAccount(config, trader, challengeId);
  const computeUnitLimit = lifecycleProtocol.releaseAccountCuLimit;
  return { instructions: [ComputeBudgetProgram.setComputeUnitLimit({ units: computeUnitLimit }), instruction], requiredSigners: [trader], computeUnitLimit };
}

function checkEvent(config: DevelopmentConfig, emittingProgram: PublicKey, data: Uint8Array, length: number, discriminator: readonly number[]): void {
  validateDevelopmentConfig(config);
  if (!emittingProgram.equals(config.levProgramId)) throw new Error("Instruction was emitted by another program");
  checkedBytes(data, length, "event-CPI instruction");
  if (!protocol.eventCpiTag.every((value, index) => data[index] === value) || !discriminator.every((value, index) => data[index + 8] === value)) {
    throw new Error("Invalid event-CPI tag or requested event discriminator");
  }
}

export function decodePassRequestedCpi(config: DevelopmentConfig, emittingProgram: PublicKey, data: Uint8Array): PassRequested {
  const layout = lifecycleProtocol.types.PassRequested;
  checkEvent(config, emittingProgram, data, layout.length, layout.discriminator);
  return readPassRequested(data);
}

export function decodeAccountAbandonedCpi(config: DevelopmentConfig, emittingProgram: PublicKey, data: Uint8Array): AccountAbandoned {
  const layout = lifecycleProtocol.types.AccountAbandoned;
  checkEvent(config, emittingProgram, data, layout.length, layout.discriminator);
  return readAccountAbandoned(data);
}
