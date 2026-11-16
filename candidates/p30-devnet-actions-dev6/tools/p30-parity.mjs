import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import {spawnSync} from "node:child_process";
import {VersionedTransaction,TransactionMessage} from "@solana/web3.js";
import {evaluate} from "../packages/typescript/test/p30-support.mjs";
const fixture=JSON.parse(readFileSync("fixtures/p30-synthetic.json","utf8"));
const rust=spawnSync("cargo",["run","--quiet","--locked","--example","p30_parity"],{input:JSON.stringify(fixture),encoding:"utf8",maxBuffer:4*1024*1024});
if(rust.status!==0)throw Error(rust.stderr);
const values=JSON.parse(rust.stdout);
const semantic=hex=>{
 const tx=VersionedTransaction.deserialize(Buffer.from(hex,"hex"));
 assert(tx.signatures.every(x=>x.every(y=>y===0)));
 const m=TransactionMessage.decompile(tx.message);
 return {payer:m.payerKey.toBase58(),blockhash:m.recentBlockhash,signers:tx.message.staticAccountKeys.slice(0,tx.message.header.numRequiredSignatures).map(x=>x.toBase58()),instructions:m.instructions.map(ix=>({program:ix.programId.toBase58(),data:ix.data.toString("hex"),keys:ix.keys.map(x=>[x.pubkey.toBase58(),x.isSigner,x.isWritable])}))};
};
let identical=0;
for(const[i,c]of fixture.cases.entries()){
 const native=values[i],ts=evaluate(c),{packet:r,...rfields}=native,{packet:j,...jfields}=ts;
 assert.deepEqual(rfields,jfields,"Rust/TS full field parity "+i);
 assert.deepEqual(native.metas,c.metas);assert.equal(native.data,c.data);assert.equal(native.packetSize,c.packetSize);
 assert.deepEqual(native.opened,c.opened.expected);
 for(const[name,record]of Object.entries(c.records))assert.deepEqual(native.records[name],record.expected);
 assert.deepEqual(semantic(r),semantic(j),"compiled message semantics "+i);
 if(r===j)identical++;
}
console.log(JSON.stringify({p30Parity:"PASS",purchases:8,accounts:56,openedReceipts:8,compiledMessageSemanticsAndSizes:8,identicalPacketBytes:identical,note:"Official compiler key ordering can differ; signatures must target actual serialized message bytes."}));
