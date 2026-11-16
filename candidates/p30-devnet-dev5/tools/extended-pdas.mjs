import { readFileSync } from "node:fs";
import { PublicKey } from "@solana/web3.js";

const lev = new PublicKey(JSON.parse(readFileSync("fixtures/upstream/lev/idl.json")).address);
const vault = new PublicKey(JSON.parse(readFileSync("fixtures/upstream/vault/idl.json")).address);
const key = value => new PublicKey(Buffer.from(value, "hex"));
const derive = (program, ...seeds) => {
  const [address, bump] = PublicKey.findProgramAddressSync(seeds, program);
  return { address: address.toBase58(), bump };
};
const integer = (value, size) => {
  const buffer = Buffer.alloc(size);
  if (size === 2) buffer.writeUInt16LE(value); else buffer.writeBigUInt64LE(BigInt(value));
  return buffer;
};
const text = value => Buffer.from(value);
const cases = JSON.parse(readFileSync(0, "utf8"));
process.stdout.write(JSON.stringify(cases.map(input => {
  const trader = key(input.trader);
  const mint = key(input.mint);
  const vaultState = derive(vault, text("vault_state"), new PublicKey(input.admins[0]).toBuffer(), new PublicKey(input.admins[1]).toBuffer());
  const pdas = {
    ruleset: derive(lev, text("ruleset"), integer(input.rulesetVersion, 2)),
    market: derive(lev, text("market"), integer(input.marketId, 2)),
    config: derive(lev, text("config")), vaultState,
    pool: derive(vault, text("pool"), new PublicKey(vaultState.address).toBuffer(), mint.toBuffer()),
    wallet: derive(lev, text("wallet"), trader.toBuffer()),
    tradingAccount: derive(lev, text("acct"), trader.toBuffer(), integer(input.nextChallengeId, 8)),
    previousTradingAccount: derive(lev, text("acct"), trader.toBuffer(), integer(input.previousChallengeId, 8)),
    sectorAuthority: derive(lev, text("setl8_sector_authority")),
    productRegistry: derive(vault, text("product_registry"), lev.toBuffer()),
    vaultTraderState: derive(vault, text("trader_state"), lev.toBuffer(), trader.toBuffer(), integer(input.nextChallengeId, 8)),
    previousVaultTraderState: derive(vault, text("trader_state"), lev.toBuffer(), trader.toBuffer(), integer(input.previousChallengeId, 8)),
    eventAuthority: derive(lev, text("__event_authority")),
  };
  const slots = {
    trader: trader.toBase58(), payer: trader.toBase58(), config: pdas.config.address, ruleset: pdas.ruleset.address,
    wallet: pdas.wallet.address, trading_account: pdas.tradingAccount.address, prev_trading_account: pdas.previousTradingAccount.address,
    sector_authority: pdas.sectorAuthority.address, vault_program: vault.toBase58(), product_registry: pdas.productRegistry.address,
    vault_trader_state: pdas.vaultTraderState.address, prev_vault_trader_state: pdas.previousVaultTraderState.address,
    vault_state: vaultState.address, trader_token_account: key(input.traderTokenAccount).toBase58(), mint: mint.toBase58(),
    pool_token_account: pdas.pool.address, vault_sl8_token_account: key(input.vaultSl8TokenAccount).toBase58(), fee_token_account: key(input.feeTokenAccount).toBase58(),
    token_program: "TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA", system_program: "11111111111111111111111111111111",
    event_authority: pdas.eventAuthority.address, program: lev.toBase58(),
  };
  return { pdas, slots, vaultHex: vault.toBuffer().toString("hex") };
})));
