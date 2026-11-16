import assert from "node:assert/strict";
import test from "node:test";
import {readFileSync} from "node:fs";
import {PublicKey,ComputeBudgetInstruction} from "@solana/web3.js";
import * as sdk from "../dist/index.js";
import {config} from "./extended-support.mjs";

const key=value=>new PublicKey(new Uint8Array(32).fill(value));
test("permissionless finalization derives tally/claim identities and budgets a separate payer",()=>{
const input={payer:key(10),trader:key(11),challengeId:(1n<<64n)-1n,nextRequestId:(1n<<64n)-1n,vaultBuildProfile:"localnet"};
const plan=sdk.buildFinalizePassPlan(config,input);const instruction=plan.instructions[1];
assert.equal(plan.computeUnitLimit,400000);assert.equal(ComputeBudgetInstruction.decodeSetComputeUnitLimit(plan.instructions[0]).units,400000);
assert(instruction.keys[0].pubkey.equals(input.payer));assert(instruction.keys[0].isSigner&&instruction.keys[0].isWritable);assert(instruction.keys[3].pubkey.equals(sdk.derivePayoutTally(config.levProgramId)[0]));
const state=sdk.deriveVaultTraderState(config,input.trader,input.challengeId)[0];assert(instruction.keys[10].pubkey.equals(sdk.derivePayoutClaim(config,state,input.nextRequestId)[0]));
const message=sdk.compileUnsignedTransaction(config,{feePayer:input.payer,recentBlockhash:key(12).toBase58(),instructions:plan.instructions.slice(1),computeUnitLimit:plan.computeUnitLimit,format:"legacy"});assert.equal(message.requiredSigners.length,1);assert(message.requiredSigners[0].equals(input.payer));
for(const nextRequestId of [-1n,1n<<64n,1,"1"])assert.throws(()=>sdk.buildFinalizePassPlan(config,{...input,nextRequestId}));
});

test("settlement plans preserve claim triples, canonical ATAs and documented budget",()=>{
const fixtures=JSON.parse(readFileSync(new URL("../../../fixtures/full-vault.json",import.meta.url))).accounts;
const fixture=fixtures.find(value=>value.kind==="VaultState");const state=sdk.decodeVaultAccount(config,fixture.profile,new PublicKey(fixture.address),config.vaultProgramId,Buffer.from(fixture.data,"hex")).value;
const claims=Array.from({length:6},(_,index)=>({address:key(20+index),traderWallet:key(30+index)}));const plan=sdk.buildSettleClaimsPlan(config,fixture.profile,key(17),state,claims);const instruction=plan.instructions[1];
assert.equal(plan.computeUnitLimit,400000);assert.equal(instruction.keys.length,25);
for(const[index,claim]of claims.entries()){
const triple=instruction.keys.slice(7+index*3,10+index*3);assert(triple[0].pubkey.equals(claim.address));assert(triple[1].pubkey.equals(sdk.deriveAssociatedTokenAccount(claim.traderWallet,state.usdcMint)[0]));assert(triple[2].pubkey.equals(sdk.deriveAssociatedTokenAccount(claim.traderWallet,state.usdtMint)[0]));assert(triple.every(meta=>meta.isWritable&&!meta.isSigner));
}
const message=sdk.compileUnsignedTransaction(config,{feePayer:key(17),recentBlockhash:key(18).toBase58(),instructions:plan.instructions.slice(1),computeUnitLimit:plan.computeUnitLimit,format:"legacy"});assert(message.transactionSize<=1232);
for(const invalid of [[],[...claims,claims[0]],[claims[0],claims[0]]])assert.throws(()=>sdk.buildSettleClaimsPlan(config,fixture.profile,key(17),state,invalid));
});
