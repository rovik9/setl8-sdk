import assert from "node:assert/strict";
import test from "node:test";
import {readFileSync} from "node:fs";
import {PublicKey} from "@solana/web3.js";
import * as sdk from "../dist/index.js";
import {config} from "./extended-support.mjs";
import {instructionCase,accountCase,bytes,convert} from "./full-support.mjs";

const load=path=>JSON.parse(readFileSync(new URL(path,import.meta.url)));
const fixtures=load("../../../fixtures/full-bindings.json").instructions;
const accounts=load("../../../fixtures/full-vault.json").accounts;
const schema=load("../../../compatibility/bindings-schema.json");
const namespace=fixture=>fixture.program==="lev"?sdk.levBindings:sdk.vaultBindings;
const program=fixture=>fixture.program==="lev"?config.levProgramId:config.vaultProgramId;

test("all 43 typed builders match independent arguments, bytes and account flags",()=>{
for(const fixture of fixtures)assert.deepEqual(instructionCase(fixture,schema),{name:fixture.name,args:fixture.expectedArgs,data:fixture.data,metas:fixture.expectedMetas});
});

test("all instruction decoders reject truncated, trailing, unknown and wrong-program data",()=>{
const seen=new Set();
for(const fixture of fixtures){
const identity=fixture.program+fixture.name;if(seen.has(identity))continue;seen.add(identity);
const api=namespace(fixture);const data=bytes(fixture.data);
for(let length=0;length<data.length;length++)assert.throws(()=>api.decodeInstruction(config,program(fixture),data.subarray(0,length)),sdk.DecodeError);
assert.throws(()=>api.decodeInstruction(config,program(fixture),Buffer.concat([data,Buffer.of(0)])),sdk.DecodeError);
const altered=Buffer.from(data);altered.fill(255,0,8);assert.throws(()=>api.decodeInstruction(config,program(fixture),altered),sdk.DecodeError);
assert.throws(()=>api.decodeInstruction(config,new PublicKey(new Uint8Array(32)),data),sdk.DecodeError);
}
});

test("admin flags obey handler requirements and cannot unpause with one admin",()=>{
for(const fixture of fixtures.filter(value=>value.program==="lev"&&value.accounts.adminA)){
const either=["create_market","update_market"].includes(fixture.name)||(fixture.name==="set_paused"&&fixture.args.paused);
for(const approval of ["both","adminA","adminB"]){
const changed={...fixture,approval};if(either||approval==="both"){const result=instructionCase(changed,schema);const definition=schema.lev.instructions.find(value=>value.name===fixture.name);for(const [index,account]of definition.accounts.entries())if(account.name==="admin_a"||account.name==="admin_b")assert.equal(result.metas[index][1],approval!== (account.name==="admin_a"?"adminB":"adminA"));}
else assert.throws(()=>instructionCase(changed,schema),/Both admins/);
}
}
});

test("fixed program addresses, numeric narrowing and remaining-account rules are checked",()=>{
const fixture=fixtures.find(value=>value.program==="vault"&&value.name==="deposit_bond");
assert.throws(()=>instructionCase({...fixture,accounts:{...fixture.accounts,tokenProgram:config.levProgramId.toBase58()}},schema));
assert.throws(()=>instructionCase({...fixture,args:{...fixture.args,principal:undefined}},schema));
const changed={...fixture,args:{...fixture.args,term:"Unknown"}};assert.throws(()=>instructionCase(changed,schema));
const settlement=fixtures.find(value=>value.name==="settle_claims");
for(const remaining of [[],settlement.remaining.slice(0,2),Array(21).fill(settlement.remaining[0]),settlement.remaining.map(value=>({...value,isWritable:false})),settlement.remaining.map(value=>({...value,isSigner:true}))])assert.throws(()=>instructionCase({...settlement,remaining},schema));
const ordinary=fixtures.find(value=>value.name==="confirm_pass");assert.throws(()=>instructionCase({...ordinary,remaining:settlement.remaining},schema));
const journal=fixtures.find(value=>value.name==="post_journal");assert.throws(()=>instructionCase({...journal,remaining:settlement.remaining},schema));
});

test("all six source-defined vault accounts preserve fields, padding and identity",()=>{
for(const fixture of accounts){
assert.deepEqual(accountCase(fixture),fixture.expected);
const data=bytes(fixture.data);const address=new PublicKey(fixture.address);
for(let length=0;length<data.length;length++)assert.throws(()=>sdk.decodeVaultAccount(config,fixture.profile,address,config.vaultProgramId,data.subarray(0,length)),sdk.DecodeError);
assert.throws(()=>sdk.decodeVaultAccount(config,fixture.profile,address,config.levProgramId,data),sdk.DecodeError);
assert.throws(()=>sdk.decodeVaultAccount(config,fixture.profile,config.levProgramId,config.vaultProgramId,data),sdk.DecodeError);
assert.throws(()=>sdk.decodeVaultAccount(config,fixture.profile,address,config.vaultProgramId,Buffer.concat([data,Buffer.of(0)])),sdk.DecodeError);
const storage=Buffer.concat([Buffer.alloc(7),data,Buffer.alloc(9)]);const value=sdk.decodeVaultAccount(config,fixture.profile,address,config.vaultProgramId,storage.subarray(7,7+data.length));storage.fill(0);assert.deepEqual((()=>{const replace=value=>value instanceof PublicKey?value.toBase58():value instanceof Uint8Array?Buffer.from(value).toString("hex"):Array.isArray(value)?value.map(replace):value&&typeof value==="object"?Object.fromEntries(Object.entries(value).map(([key,entry])=>[key,replace(entry)])):typeof value==="bigint"||typeof value==="number"?String(value):value;return replace(value);})(),fixture.expected);
}
});

test("tally accepts appended sector data; queued payout outcomes remain distinct",()=>{
const address=sdk.derivePayoutTally(config.levProgramId)[0];const data=Buffer.alloc(35);data.write("SL8TALLY");data[8]=1;data.writeBigUInt64LE((1n<<64n)-1n,9);data.writeBigUInt64LE((1n<<64n)-1n,17);data.fill(9,25);
assert.deepEqual(sdk.decodePayoutTally(config.levProgramId,address,config.levProgramId,data),{requestedCount:(1n<<64n)-1n,requestedTotal:(1n<<64n)-1n});
for(let length=0;length<25;length++)assert.throws(()=>sdk.decodePayoutTally(config.levProgramId,address,config.levProgramId,data.subarray(0,length)));
assert.equal(sdk.decodePayoutOutcome(config,config.vaultProgramId,Buffer.of(0)),"Paid");assert.equal(sdk.decodePayoutOutcome(config,config.vaultProgramId,Buffer.of(1)),"Abandoned");assert.equal(sdk.decodeActivityOutcome(config,config.vaultProgramId,Buffer.of(2)),"Abandoned");
for(const bad of [Buffer.alloc(0),Buffer.of(3),Buffer.of(0,0)]){assert.throws(()=>sdk.decodePayoutOutcome(config,config.vaultProgramId,bad));assert.throws(()=>sdk.decodeActivityOutcome(config,config.vaultProgramId,bad));}
});

test("vault enum/flag/bump/count corruption and instruction vector bombs are rejected",()=>{
for(const[kind,offset,value]of [["TraderState",96,4],["TraderState",113,2],["BondPosition",88,2],["PayoutClaim",136,2],["VaultState",256,2],["BondCapTracker",56,0]]){
const fixture=accounts.find(item=>item.kind===kind);const data=bytes(fixture.data);data[offset]=value;
assert.throws(()=>sdk.decodeVaultAccount(config,fixture.profile,new PublicKey(fixture.address),config.vaultProgramId,data),sdk.DecodeError,kind);
}
const registry=accounts.find(item=>item.kind==="ProductRegistry");const data=bytes(registry.data);data.writeUInt32LE(0xffffffff,40);assert.throws(()=>sdk.decodeVaultAccount(config,registry.profile,new PublicKey(registry.address),config.vaultProgramId,data),sdk.DecodeError);
const source=fixtures.find(item=>item.name==="post_journal");const oversized=Buffer.concat([bytes(source.data).subarray(0,8),Buffer.alloc(4),Buffer.alloc(8193)]);oversized.writeUInt32LE(8193,8);assert.throws(()=>sdk.levBindings.decodeInstruction(config,config.levProgramId,oversized),sdk.DecodeError);
const registration=fixtures.find(item=>item.name==="register_product");const altered=bytes(registration.data);altered.writeUInt32LE(0xffffffff,42);assert.throws(()=>sdk.vaultBindings.decodeInstruction(config,config.vaultProgramId,altered),sdk.DecodeError);
});
