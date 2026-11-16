import { PublicKey } from "@solana/web3.js";
import { p30Devnet } from "../dist/index.js";
export const context=()=>new p30Devnet.Context(p30Devnet.reviewedDescriptor());
export const input=c=>({trader:new PublicKey(c.trader),nextChallengeId:BigInt(c.challengeId),tierIndex:c.tierIndex,mint:c.mint});
export const bytes=s=>new Uint8Array(Buffer.from(s,"hex"));
export function normal(value) {
 if(value instanceof PublicKey)return value.toBase58();
 if(value instanceof Uint8Array)return Array.from(value,x=>x.toString());
 if(typeof value==="bigint"||typeof value==="number")return value.toString();
 if(Array.isArray(value))return value.map(normal);
 if(value!==null&&typeof value==="object")return Object.fromEntries(Object.entries(value).map(([k,v])=>[k,normal(v)]));
 return value;
}
export const expectation=c=>({purchase:input(c),sizeS:2500000000n,genesisHash:new Uint8Array(c.opened.expected.genesisHash.map(Number))});
export const decodeRecord=(ctx,name,record,b=bytes(record.data),address=new PublicKey(record.address),owner=new PublicKey(record.owner))=>ctx["decode"+name](address,owner,b);
export function evaluate(c) {
 const ctx=context(),request=input(c),ix=ctx.buildOpenAccount(request);
 const records=Object.fromEntries(Object.entries(c.records).map(([name,r])=>[name,normal(decodeRecord(ctx,name,r))]));
 const opened=ctx.decodeOpenedReceipt(new PublicKey(p30Devnet.reviewedDescriptor().levProgramId),bytes(c.opened.data),expectation(c));
 const tx=ctx.compilePurchase(request,new PublicKey(new Uint8Array(32).fill(7)).toBase58(),c.priorityFee===null?undefined:BigInt(c.priorityFee));
 return{records,opened:normal(opened),data:ix.data.toString("hex"),metas:ix.keys.map(x=>({...x,pubkey:x.pubkey.toBase58()})),packetSize:tx.transactionSize,packet:Buffer.from(tx.unsignedTransaction).toString("hex")};
}
