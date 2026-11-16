import { Buffer } from "buffer";
import { PublicKey, TransactionInstruction } from "@solana/web3.js";
import { type DevelopmentConfig, validateDevelopmentConfig } from "./config.js";
import { protocol } from "./generated.js";
import { checkedBytes } from "./order.js";

export function deriveTradingAccount(config: DevelopmentConfig, trader: PublicKey, challengeId: bigint): [PublicKey, number] {
  validateDevelopmentConfig(config);
  if (typeof challengeId !== "bigint" || challengeId < 0n || challengeId > (1n << 64n) - 1n) {
    throw new RangeError("challengeId must be a u64 bigint");
  }
  const challenge = new Uint8Array(8);
  new DataView(challenge.buffer).setBigUint64(0, challengeId, true);
  return PublicKey.findProgramAddressSync([new TextEncoder().encode("acct"), trader.toBytes(), challenge], config.levProgramId);
}

export function deriveEventAuthority(config: DevelopmentConfig): [PublicKey, number] {
  validateDevelopmentConfig(config);
  return PublicKey.findProgramAddressSync([new TextEncoder().encode("__event_authority")], config.levProgramId);
}

export function buildCancelPass(config: DevelopmentConfig, trader: PublicKey, challengeId: bigint): TransactionInstruction {
  const [tradingAccount] = deriveTradingAccount(config, trader, challengeId);
  const [eventAuthority] = deriveEventAuthority(config);
  return new TransactionInstruction({
    programId: config.levProgramId,
    keys: [
      { pubkey: trader, isSigner: true, isWritable: false },
      { pubkey: tradingAccount, isSigner: false, isWritable: true },
      { pubkey: eventAuthority, isSigner: false, isWritable: false },
      { pubkey: config.levProgramId, isSigner: false, isWritable: false },
    ],
    data: Buffer.from(protocol.cancelPassDiscriminator),
  });
}

export interface PassCancelled {
  account: PublicKey;
  phase: number;
  time: bigint;
}

export function decodePassCancelledCpi(config: DevelopmentConfig, emittingProgram: PublicKey, data: Uint8Array): PassCancelled {
  validateDevelopmentConfig(config);
  if (!emittingProgram.equals(config.levProgramId)) throw new Error("Instruction was emitted by another program");
  checkedBytes(data, 57, "PassCancelled event-CPI instruction");
  if (!protocol.eventCpiTag.every((value, index) => data[index] === value) ||
      !protocol.passCancelledDiscriminator.every((value, index) => data[index + 8] === value)) {
    throw new Error("Invalid event-CPI tag or PassCancelled discriminator");
  }
  return { account: new PublicKey(data.subarray(16, 48)), phase: data[48]!,
    time: new DataView(data.buffer, data.byteOffset, data.byteLength).getBigInt64(49, true) };
}

