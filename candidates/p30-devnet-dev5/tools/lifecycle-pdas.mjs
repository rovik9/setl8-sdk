import { readFileSync } from "node:fs";
import { PublicKey } from "@solana/web3.js";

const lev = new PublicKey(JSON.parse(readFileSync(new URL("../fixtures/upstream/lev/idl.json", import.meta.url))).address);
const vault = new PublicKey(JSON.parse(readFileSync(new URL("../fixtures/upstream/vault/idl.json", import.meta.url))).address);
const derive = (seeds, program) => {
  const [address, bump] = PublicKey.findProgramAddressSync(seeds, program);
  return { address: address.toBase58(), bump };
};
const cases = JSON.parse(readFileSync(0, "utf8"));
process.stdout.write(JSON.stringify(cases.map(value => {
  const trader = new PublicKey(Buffer.from(value.trader, "hex"));
  const challenge = Buffer.alloc(8);
  challenge.writeBigUInt64LE(BigInt(value.challengeId));
  return {
    trader: trader.toBase58(), program: lev.toBase58(), vault: vault.toBase58(),
    tradingAccount: derive([Buffer.from("acct"), trader.toBuffer(), challenge], lev),
    wallet: derive([Buffer.from("wallet"), trader.toBuffer()], lev),
    config: derive([Buffer.from("config")], lev),
    sectorAuthority: derive([Buffer.from("setl8_sector_authority")], lev),
    productRegistry: derive([Buffer.from("product_registry"), lev.toBuffer()], vault),
    vaultTraderState: derive([Buffer.from("trader_state"), lev.toBuffer(), trader.toBuffer(), challenge], vault),
    eventAuthority: derive([Buffer.from("__event_authority")], lev),
  };
})));
