import test from "node:test";
import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import {PublicKey,VersionedTransaction} from "@solana/web3.js";
import {p30Devnet,createDevelopmentConfig,protocol} from "../dist/index.js";
import {context,input,bytes,expectation,decodeRecord,evaluate} from "./p30-support.mjs";
const fixture=JSON.parse(readFileSync(new URL("../../../fixtures/p30-synthetic.json",import.meta.url),"utf8"));
test("P30 descriptor: exact tuple, all fields, types, own keys and no getters",()=>{
 const good=p30Devnet.reviewedDescriptor();
 for(const name of Object.keys(good)){
  assert.throws(()=>new p30Devnet.Context({...good,[name]:"changed"}),name);
  const bad={...good};delete bad[name];assert.throws(()=>new p30Devnet.Context(bad),name);
 }
 for(const bad of [null,[],{},Object.create(good),{...good,schemaVersion:1},{...good,levProgramId:protocol.levProgramId},{...good,keyPath:"refused"}])assert.throws(()=>new p30Devnet.Context(bad));
 const bad={...good};Object.defineProperty(bad,"feeWallet",{get(){throw Error("getter executed")}});assert.throws(()=>new p30Devnet.Context(bad),/InvalidValue/);
 assert(Object.isFrozen(good));assert(Object.isFrozen(context()));
});
test("P30 independent fixtures: all purchase metas, arguments, receipts and every decoded field",()=>{
 for(const c of fixture.cases){const got=evaluate(c);assert.equal(got.data,c.data);assert.deepEqual(got.metas,c.metas);assert.equal(got.packetSize,c.packetSize);assert.deepEqual(got.opened,c.opened.expected);
  for(const[name,r]of Object.entries(c.records))assert.deepEqual(got.records[name],r.expected,name);
 }
});
test("P30 readers: every truncation plus trailing bytes, owner, discriminator, address and bump",()=>{
 const ctx=context(),offsets={WalletProfile:49,TradingAccount:164,SectorConfig:173,RuleSet:520,ProductRegistry:118,TraderState:114,VaultState:289};
 for(const c of fixture.cases)for(const[name,r]of Object.entries(c.records)){
  const raw=bytes(r.data);for(let n=0;n<raw.length;n++)assert.throws(()=>decodeRecord(ctx,name,r,raw.slice(0,n)),name+"@"+n);
  assert.throws(()=>decodeRecord(ctx,name,r,new Uint8Array([...raw,0])));
  assert.throws(()=>decodeRecord(ctx,name,r,raw,PublicKey.default));
  assert.throws(()=>decodeRecord(ctx,name,r,raw,new PublicKey(r.address),PublicKey.default));
  for(const offset of[0,offsets[name]]){const bad=raw.slice();bad[offset]^=1;assert.throws(()=>decodeRecord(ctx,name,r,bad));}
 }
});
test("P30 readers: malformed flags/counts, other products, mints and public destinations",()=>{
 const ctx=context(),c=fixture.cases[0];
 for(const[name,offset,value]of[["WalletProfile",50,2],["TradingAccount",160,2],["TradingAccount",158,4],["TradingAccount",162,4],["TradingAccount",159,0],["SectorConfig",172,2],["SectorConfig",8,0],["SectorConfig",168,2],["RuleSet",12,0],["RuleSet",13,6],["ProductRegistry",70,2],["ProductRegistry",40,255],["ProductRegistry",79,255],["ProductRegistry",93,3],["ProductRegistry",8,0],["TraderState",96,4],["TraderState",113,2],["TraderState",40,0],["VaultState",256,2],["VaultState",8,0],["VaultState",72,0],["VaultState",136,0]]){
  const r=c.records[name],bad=bytes(r.data);bad[offset]=value;assert.throws(()=>decodeRecord(ctx,name,r,bad),name+"@"+offset);
 }
});
test("P30 purchase validation: all privilege bits, all accounts, program and data must match",()=>{
 const ctx=context(),request=input(fixture.cases[0]),ix=ctx.buildOpenAccount(request);ctx.validatePurchaseInstruction(request,ix);
 for(let i=0;i<ix.keys.length;i++)for(const field of["isSigner","isWritable","pubkey"]){
  const bad=ctx.buildOpenAccount(request);bad.keys[i][field]=field==="pubkey"?new PublicKey(new Uint8Array(32).fill(42)):!bad.keys[i][field];assert.throws(()=>ctx.validatePurchaseInstruction(request,bad));
 }
 const bad=ctx.buildOpenAccount(request);bad.programId=new PublicKey(protocol.levProgramId);assert.throws(()=>ctx.validatePurchaseInstruction(request,bad));
 const extra=ctx.buildOpenAccount(request);extra.data=Buffer.concat([extra.data,Buffer.from([0])]);assert.throws(()=>ctx.validatePurchaseInstruction(request,extra));
 const short=ctx.buildOpenAccount(request);short.keys.pop();assert.throws(()=>ctx.validatePurchaseInstruction(request,short));
 for(const change of[{tierIndex:10},{tierIndex:-1},{tierIndex:0.5},{mint:"production-usdc"},{mint:new PublicKey(protocol.levProgramId)},{nextChallengeId:0},{nextChallengeId:-1n},{nextChallengeId:1n<<64n}])assert.throws(()=>ctx.buildOpenAccount({...request,...change}));
});
test("P30 Opened correlation: origin, prefix, exact length and all expected identities",()=>{
 const ctx=context(),c=fixture.cases[0],p=new PublicKey(p30Devnet.reviewedDescriptor().levProgramId),b=bytes(c.opened.data),want=expectation(c);
 for(let n=0;n<b.length;n++)assert.throws(()=>ctx.decodeOpenedReceipt(p,b.slice(0,n),want));
 assert.throws(()=>ctx.decodeOpenedReceipt(PublicKey.default,b,want));assert.throws(()=>ctx.decodeOpenedReceipt(p,new Uint8Array([...b,0]),want));
 for(const offset of[0,8,16,48,80,88,96,97,98,100]){const bad=b.slice();bad[offset]^=1;assert.throws(()=>ctx.decodeOpenedReceipt(p,bad,want));}
 assert.throws(()=>ctx.decodeOpenedReceipt(p,b,{...want,sizeS:want.sizeS+1n}));
 assert.throws(()=>ctx.decodeOpenedReceipt(p,b,{...want,genesisHash:new Uint8Array(31)}));
 assert.throws(()=>ctx.decodeOpenedReceipt(p,b,{...want,purchase:{...want.purchase,nextChallengeId:1n}}));
});
test("P30 purchase compile: fixed budget, legacy, exact priority fee and zero signatures",()=>{
 const ctx=context(),request=input(fixture.cases[0]),blockhash=new PublicKey(new Uint8Array(32).fill(7)).toBase58();
 for(const fee of[undefined,0n,(1n<<64n)-1n]){
  const tx=ctx.compilePurchase(request,blockhash,fee),decoded=VersionedTransaction.deserialize(tx.unsignedTransaction);
  assert.equal(tx.format,"legacy");assert.equal(tx.computeUnitLimit,400000);assert(tx.transactionSize<=1232);assert.equal(tx.requiredSigners[0].toBase58(),request.trader.toBase58());
  assert.equal(tx.requiredSigners.length,1);assert(decoded.signatures.every(x=>x.every(y=>y===0)));
 }
 for(const fee of[-1n,1n<<64n,1])assert.throws(()=>ctx.compilePurchase(request,blockhash,fee));
 assert.throws(()=>ctx.compilePurchase(request,"bad"));
 const plan=ctx.buildOpenAccountPlan(request);assert.equal(plan.instructions.length,2);assert.equal(plan.requiredSigners[0].toBase58(),request.trader.toBase58());
});
test("P30 keeps original DevelopmentConfig gate unchanged and exposes no action extensions",()=>{
 const old={interfaceId:protocol.interfaceId,cluster:"localnet",genesisHash:new Uint8Array(32).fill(7),levProgramId:new PublicKey(protocol.levProgramId),vaultProgramId:new PublicKey(protocol.vaultProgramId)};
 createDevelopmentConfig(old);assert.throws(()=>createDevelopmentConfig({...old,cluster:"devnet"}));
 const d=p30Devnet.reviewedDescriptor();assert.throws(()=>createDevelopmentConfig({...old,levProgramId:new PublicKey(d.levProgramId),vaultProgramId:new PublicKey(d.vaultProgramId)}));
 for(const name of["buildResetAccount","buildFinalizePassPlan","buildEvaluatorBatchPlan","sign","submit"])assert.equal(typeof context()[name],"undefined");
});
