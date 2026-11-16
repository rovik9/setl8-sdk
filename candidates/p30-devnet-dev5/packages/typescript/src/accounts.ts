import { PublicKey } from "@solana/web3.js";
import { type DevelopmentConfig, validateDevelopmentConfig } from "./config.js";
import { deriveTradingAccount } from "./lev.js";
import { deriveWalletProfile } from "./lifecycle.js";
import { lifecycleProtocol, readTradingAccount, readWalletProfile, type TradingAccount, type WalletProfile } from "./lifecycle-generated.js";
import { checkedBytes } from "./order.js";

export type AccountDecodeErrorCode = "WrongOwner" | "InvalidLength" | "InvalidDiscriminator" | "InvalidAddress" | "InvalidBump" | "InvalidFlag" | "UnknownStatus" | "UnknownPassState";

export class AccountDecodeError extends Error {
  constructor(readonly code: AccountDecodeErrorCode) {
    super(`Invalid Setl8 account: ${code}`);
    this.name = "AccountDecodeError";
  }
}

function checkHeader(config: DevelopmentConfig, owner: PublicKey, data: Uint8Array, length: number, discriminator: readonly number[]): void {
  validateDevelopmentConfig(config);
  if (!owner.equals(config.levProgramId)) throw new AccountDecodeError("WrongOwner");
  try { checkedBytes(data, length, "account"); } catch { throw new AccountDecodeError("InvalidLength"); }
  if (!discriminator.every((value, index) => data[index] === value)) throw new AccountDecodeError("InvalidDiscriminator");
}

function checkIdentity(address: PublicKey, bump: number, expected: [PublicKey, number]): void {
  if (!address.equals(expected[0])) throw new AccountDecodeError("InvalidAddress");
  if (bump !== expected[1]) throw new AccountDecodeError("InvalidBump");
}

export function decodeTradingAccount(config: DevelopmentConfig, address: PublicKey, owner: PublicKey, data: Uint8Array): TradingAccount {
  const layout = lifecycleProtocol.types.TradingAccount;
  checkHeader(config, owner, data, layout.length, layout.discriminator);
  const account = readTradingAccount(data);
  checkIdentity(address, account.bump, deriveTradingAccount(config, account.trader, account.challengeId));
  if ([account.latch, account.flat, account.tightOn, account.held].some(flag => flag > 1)) throw new AccountDecodeError("InvalidFlag");
  if (account.status > 3) throw new AccountDecodeError("UnknownStatus");
  if (account.passPending > 3) throw new AccountDecodeError("UnknownPassState");
  return account;
}

export function decodeWalletProfile(config: DevelopmentConfig, address: PublicKey, owner: PublicKey, data: Uint8Array): WalletProfile {
  const layout = lifecycleProtocol.types.WalletProfile;
  checkHeader(config, owner, data, layout.length, layout.discriminator);
  const account = readWalletProfile(data);
  checkIdentity(address, account.bump, deriveWalletProfile(config, account.trader));
  if (account.banned > 1) throw new AccountDecodeError("InvalidFlag");
  return account;
}
