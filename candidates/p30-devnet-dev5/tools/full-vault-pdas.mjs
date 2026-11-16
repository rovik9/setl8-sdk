import {readFileSync} from "node:fs";
import {PublicKey} from "@solana/web3.js";
const vault=new PublicKey(JSON.parse(readFileSync("fixtures/upstream/vault/idl.json")).address);
const integer=value=>{const bytes=Buffer.alloc(8);bytes.writeBigUInt64LE(BigInt(value));return bytes;};
const key=value=>new PublicKey(value).toBuffer();
const text=value=>Buffer.from(value);
const profiles={default:["SL89fcsKAuWYtkEJah86WLLBxCiHd1DeNczpsDjSHDJ","RovSQZxURnNgNkf7WkzRJTnhSBuN6tdfG2CQxp3rzKZ"],localnet:["9SWJUtUBp1AyqfmAAFffbRfb4Qnr2u6Jqek8vHZMkFKP","D1EuhXLMWzz9Ypy9gkkwjpzVhEXi4RoDc6NQZv9og1m6"]};
process.stdout.write(JSON.stringify(JSON.parse(readFileSync(0,"utf8")).map(input=>{
const value=input.fields;let seeds;
switch(input.kind){
case"ProductRegistry":seeds=[text("product_registry"),key(value.productProgramId)];break;
case"TraderState":seeds=[text("trader_state"),key(value.productProgramId),key(value.traderWallet),integer(value.challengeId)];break;
case"VaultState":seeds=[text("vault_state"),...profiles[input.profile].map(key)];break;
case"PayoutClaim":seeds=Number(value.kind)===0?[text("payout_claim"),key(value.traderState),integer(value.requestId)]:[text("bond_claim"),key(value.traderWallet),integer(value.requestId)];break;
case"BondPosition":seeds=[text("bond"),key(value.depositor),integer(value.depositIndex)];break;
case"BondCapTracker":seeds=[text("bond_cap"),key(value.depositor)];break;
}
const[address,bump]=PublicKey.findProgramAddressSync(seeds,vault);return{address:address.toBase58(),bump};
})));
