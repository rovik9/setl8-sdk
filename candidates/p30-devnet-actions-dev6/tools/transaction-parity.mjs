import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import {spawnSync} from "node:child_process";
import {PublicKey,TransactionInstruction,VersionedTransaction,TransactionMessage,AddressLookupTableProgram} from "@solana/web3.js";
import * as sdk from "../packages/typescript/dist/index.js";
import {config} from "../packages/typescript/test/extended-support.mjs";

const fixtures=JSON.parse(readFileSync("fixtures/full-bindings.json")).instructions;
const idls=Object.fromEntries(["lev","vault"].map(name=>[name,JSON.parse(readFileSync(`fixtures/upstream/${name}/idl.json`))]));
const requests=[];const payer=new PublicKey(new Uint8Array(32).fill(70));const blockhash=new PublicKey(new Uint8Array(32).fill(71));
for(const fixture of fixtures.filter((_,index)=>index%3===0)){
for(const format of ["legacy","v0"]){
const addresses=[...new Set(fixture.expectedMetas.map(meta=>meta[0]))].map(key=>new PublicKey(key));
const data=Buffer.alloc(56+addresses.length*32);data.writeUInt32LE(1);data.writeBigUInt64LE((1n<<64n)-1n,4);data.writeBigUInt64LE(50n,12);addresses.forEach((address,index)=>data.set(address.toBytes(),56+32*index));
requests.push({feePayer:payer.toBase58(),blockhashHex:Buffer.from(blockhash.toBytes()).toString("hex"),computeUnitLimit:271000,...(requests.length%2?{priorityFeeMicroLamports:"18446744073709551615"}:{}),format,instructions:[{program:idls[fixture.program].address,data:fixture.data,keys:fixture.expectedMetas}],lookupTables:format==="legacy"?[]:[{address:new PublicKey(new Uint8Array(32).fill(72)).toBase58(),owner:AddressLookupTableProgram.programId.toBase58(),data:data.toString("hex"),observedSlot:51}]});
}
}
const rust=spawnSync("cargo",["run","--quiet","--locked","--example","transaction_parity"],{input:JSON.stringify(requests),encoding:"utf8",maxBuffer:16*1024*1024});
if(rust.status!==0)throw new Error(rust.stderr);
const rustResults=JSON.parse(rust.stdout);assert.equal(rustResults.length,requests.length);
const semantic=(transaction,tables)=>{
const value=TransactionMessage.decompile(transaction.message,{addressLookupTableAccounts:tables});
return{payer:value.payerKey.toBase58(),blockhash:value.recentBlockhash,version:transaction.version,signers:transaction.message.staticAccountKeys.slice(0,transaction.message.header.numRequiredSignatures).map(key=>key.toBase58()).sort(),instructions:value.instructions.map(instruction=>({program:instruction.programId.toBase58(),data:instruction.data.toString("hex"),keys:instruction.keys.map(meta=>[meta.pubkey.toBase58(),meta.isSigner,meta.isWritable])}))};
};
let accepted=0;let equalBytes=0;
for(const[index,request]of requests.entries()){
const lookupTables=request.lookupTables.map(table=>({...table,address:new PublicKey(table.address),owner:new PublicKey(table.owner),data:Buffer.from(table.data,"hex")}));
let ts;
try{ts=sdk.compileUnsignedTransaction(config,{feePayer:new PublicKey(request.feePayer),recentBlockhash:blockhash.toBase58(),computeUnitLimit:request.computeUnitLimit,priorityFeeMicroLamports:request.priorityFeeMicroLamports===undefined?undefined:BigInt(request.priorityFeeMicroLamports),format:request.format,lookupTables,instructions:request.instructions.map(instruction=>new TransactionInstruction({programId:new PublicKey(instruction.program),data:Buffer.from(instruction.data,"hex"),keys:instruction.keys.map(([pubkey,isSigner,isWritable])=>({pubkey:new PublicKey(pubkey),isSigner,isWritable}))}))});}catch{ts=null;}
const native=rustResults[index];assert.equal(native!==null,ts!==null,`acceptance ${index}`);if(!native)continue;
accepted++;assert.equal(native.size,ts.transactionSize);const nativeBytes=Buffer.from(native.bytes,"hex");if(nativeBytes.equals(Buffer.from(ts.unsignedTransaction)))equalBytes++;
const tables=lookupTables.map(sdk.decodeLookupTable);const nativeTransaction=VersionedTransaction.deserialize(nativeBytes);const tsTransaction=VersionedTransaction.deserialize(ts.unsignedTransaction);
assert(nativeTransaction.signatures.every(signature=>signature.every(byte=>byte===0)));
assert.deepEqual(semantic(nativeTransaction,tables),semantic(tsTransaction,tables),`compiled semantics ${index}`);
}
console.log(`Transaction parity PASS: ${requests.length} legacy/v0 cases; ${accepted} accepted; sizes, payer, blockhash, signer sets and resolved instruction privileges agree. ${equalBytes} identical byte serializations; official compiler key-order differences are permitted.`);
