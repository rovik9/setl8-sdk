import { Buffer } from "buffer";
import {PublicKey,TransactionInstruction,ComputeBudgetProgram,TransactionMessage,VersionedTransaction} from "@solana/web3.js";
import * as base from "./p30-devnet.js";
import {expectedDescriptor as pins} from "./p30-descriptor.js";
import {actionSpecs,expectedActionsDescriptor} from "./p30-actions-spec.js";
import {Reader,DecodeError} from "./wire.js";
import {readPayoutClaim,type PayoutClaim} from "./bindings-vault.js";
import {readPassFinalized,readMarket,extendedProtocol,type Market} from "./extended-generated.js";
import {decodeJournalBatch} from "./journal.js";
import type {UnsignedTransactionResult} from "./transaction.js";
export const PROFILE_ID="p30-devnet-actions-2026-11-02-v1";
export type Descriptor=Readonly<Record<string,string>>;
export function reviewedDescriptor():Descriptor{return Object.freeze({...expectedActionsDescriptor});}
export type ActionKind=keyof typeof actionSpecs;
export interface AccountRecord{address:PublicKey;owner:PublicKey;data:Uint8Array;}
export interface Snapshots{observedSlot:bigint;chainTime:bigint;trading:AccountRecord;wallet:AccountRecord;config:AccountRecord;ruleset:AccountRecord;registry:AccountRecord;vault:AccountRecord;traderState:AccountRecord;}
export interface ActionRequest{kind:ActionKind;batchBytes?:Uint8Array;markets?:readonly number[];reason?:number;claims?:readonly AccountRecord[];}
export interface ActionPlan{instruction:TransactionInstruction;requiredSigner:PublicKey;computeUnitLimit:number;observedSlot:bigint;}
export interface QueuedClaim{address:PublicKey;requestId:bigint;amount:bigint;phase:number;toPhase:number;time:bigint;}
export interface ReceiptProvenance{signature:Uint8Array;slot:bigint;blockTime:bigint;rawTransactionSha256:Uint8Array;succeeded:boolean;finalized:boolean;}
export interface TransferEvidence{instruction:TransactionInstruction;outerIndex:number;stackHeight:number;}
export interface SettlementEvidence{provenance:ReceiptProvenance;outerIndex:number;caller:PublicKey;cycleId:bigint|null;queued:QueuedClaim;claimBefore?:AccountRecord;claimAfter?:AccountRecord;settleInstruction:TransactionInstruction;transfers:readonly TransferEvidence[];}
export interface SettlementHistory{profileId:string;account:PublicKey;trader:PublicKey;claim:PublicKey;requestId:bigint;cycleId:bigint|null;owedBefore:bigint;owedAfter:bigint;paidUsdc:bigint;paidUsdt:bigint;outcome:"ProcessedUnpaid"|"Partial"|"ClosedPaid";signature:Uint8Array;slot:bigint;blockTime:bigint;rawTransactionSha256:Uint8Array;outerIndex:number;}
/** Lossless JSON fields. Persist alongside the admitted original queue/settlement evidence. */
export function historyToTransport(h:SettlementHistory):Readonly<Record<string,string|null>>{
 const hex=(v:Uint8Array)=>Array.from(v,x=>x.toString(16).padStart(2,"0")).join("");
 return Object.freeze({profileId:h.profileId,account:h.account.toBase58(),trader:h.trader.toBase58(),claim:h.claim.toBase58(),requestId:h.requestId.toString(),cycleId:h.cycleId?.toString()??null,owedBefore:h.owedBefore.toString(),owedAfter:h.owedAfter.toString(),paidUsdc:h.paidUsdc.toString(),paidUsdt:h.paidUsdt.toString(),outcome:h.outcome,signature:hex(h.signature),slot:h.slot.toString(),blockTime:h.blockTime.toString(),rawTransactionSha256:hex(h.rawTransactionSha256),outerIndex:h.outerIndex.toString()});
}
const key=(n:keyof typeof pins)=>new PublicKey(pins[n]),lev=()=>key("levProgramId"),vault=()=>key("vaultProgramId"),token=()=>new PublicKey("TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA");
const evaluator=()=>new PublicKey(expectedActionsDescriptor.configuredEvaluator);
const ck=(v:unknown):void=>{if(!v)throw new DecodeError("InvalidValue");};
const eq=(a:Uint8Array,b:Uint8Array)=>a.length===b.length&&a.every((v,i)=>v===b[i]);
function u64(v:bigint):Uint8Array{ck(typeof v==="bigint"&&v>=0n&&v<(1n<<64n));const b=new Uint8Array(8);new DataView(b.buffer).setBigUint64(0,v,true);return b;}
function signed(v:bigint):void{ck(typeof v==="bigint"&&v>=0n&&v<1n<<63n);}
function payout(v:bigint):bigint{u64(v);ck(v>0n&&v<1n<<63n&&(v*800n)%10000n===0n);return v*800n/10000n;}
function passFields(a:{flat:number;b:bigint;sizeS:bigint;qTally:bigint}):void{ck(a.flat===1&&a.b*10000n>=a.sizeS*10800n&&(a.sizeS*280n)%10000n===0n&&a.qTally*10000n<=a.sizeS*280n);}
function sameInstruction(a:TransactionInstruction,b:TransactionInstruction):boolean{return a.programId.equals(b.programId)&&eq(a.data,b.data)&&a.keys.length===b.keys.length&&a.keys.every((m,i)=>{const n=b.keys[i];return !!n&&m.pubkey.equals(n.pubkey)&&m.isSigner===n.isSigner&&m.isWritable===n.isWritable;});}
export class Context{
 #base:base.Context;#trader:PublicKey;#id:bigint;#size:bigint;
 constructor(descriptor:unknown,baseDescriptor:unknown,trader:PublicKey,challengeId:bigint,sizeS:bigint){
  ck(descriptor!==null&&typeof descriptor==="object"&&!Array.isArray(descriptor));
  const d=descriptor as object;ck(Reflect.ownKeys(d).length===Object.keys(expectedActionsDescriptor).length);
  for(const[n,v]of Object.entries(expectedActionsDescriptor)){const p=Object.getOwnPropertyDescriptor(d,n);ck(p&&"value"in p&&p.value===v);}
  u64(challengeId);payout(sizeS);this.#base=new base.Context(baseDescriptor);this.#trader=new PublicKey(trader.toBytes());this.#id=challengeId;this.#size=sizeS;Object.freeze(this);
 }
 accountAddress():PublicKey{return this.#base.tradingAccount(this.#trader,this.#id)[0];}
 claimAddress(id:bigint):[PublicKey,number]{return PublicKey.findProgramAddressSync([new TextEncoder().encode("payout_claim"),this.#base.traderState(this.#trader,this.#id)[0].toBytes(),u64(id)],vault());}
 private state(s:Snapshots){
  u64(s.observedSlot);ck(s.observedSlot>0n);signed(s.chainTime);
  const read=<T>(r:AccountRecord,f:(a:PublicKey,o:PublicKey,b:Uint8Array)=>T)=>f.call(this.#base,r.address,r.owner,r.data);
  const account=read(s.trading,this.#base.decodeTradingAccount),wallet=read(s.wallet,this.#base.decodeWalletProfile),config=read(s.config,this.#base.decodeSectorConfig),
   rules=read(s.ruleset,this.#base.decodeRuleSet),registry=read(s.registry,this.#base.decodeProductRegistry),v=read(s.vault,this.#base.decodeVaultState),trader=read(s.traderState,this.#base.decodeTraderState);
  ck(account.trader.equals(this.#trader)&&account.challengeId===this.#id&&account.sizeS===this.#size&&account.rulesetVersion===1&&wallet.trader.equals(this.#trader));
  ck(config.evaluator.equals(evaluator())&&config.passDelaySecs>=86400&&config.passDelaySecs<=518400);
  ck(trader.traderWallet.equals(this.#trader)&&trader.challengeId===this.#id&&trader.accountSize===this.#size);
  return{account,wallet,config,rules,registry,vault:v,trader};
 }
 decodeClaim(r:AccountRecord):PayoutClaim{
  if(!r.owner.equals(vault()))throw new DecodeError("WrongOwner");
  if(!(r.data instanceof Uint8Array)||r.data.length!==138)throw new DecodeError("InvalidLength");
  const rd=new Reader(r.data);if(!rd.matches([237,161,204,160,41,151,227,6]))throw new DecodeError("InvalidDiscriminator");
  const v=readPayoutClaim(rd);rd.finish();
  ck(v.kind===0&&v.requestId>0n&&v.traderWallet.equals(this.#trader)&&v.productProgramId.equals(lev())&&v.traderState.equals(this.#base.traderState(this.#trader,this.#id)[0]));
  const [address,bump]=this.claimAddress(v.requestId);if(!r.address.equals(address))throw new DecodeError("InvalidAddress");if(v.bump!==bump)throw new DecodeError("InvalidBump");return v;
 }
 decodeTally(r:AccountRecord):{requestedCount:bigint;requestedTotal:bigint}{
  if(r.data.length!==25)throw new DecodeError("InvalidLength");
  if(!r.owner.equals(lev()))throw new DecodeError("WrongOwner");
  if(!r.address.equals(PublicKey.findProgramAddressSync([new TextEncoder().encode("payout_tally")],lev())[0]))throw new DecodeError("InvalidAddress");
  const rd=new Reader(r.data);if(!rd.matches([83,76,56,84,65,76,76,89])||rd.u8()!==1)throw new DecodeError("InvalidDiscriminator");
  const value={requestedCount:rd.u64(),requestedTotal:rd.u64()};rd.finish();return value;
 }
 decodeBtcMarket(r:AccountRecord):Market{
  if(!r.owner.equals(lev()))throw new DecodeError("WrongOwner");if(r.data.length!==128)throw new DecodeError("InvalidLength");
  const rd=new Reader(r.data);if(!rd.matches(extendedProtocol.types.Market.discriminator))throw new DecodeError("InvalidDiscriminator");const m=readMarket(rd);rd.finish();
  const [p,b]=PublicKey.findProgramAddressSync([new TextEncoder().encode("market"),new Uint8Array(2)],lev());
  ck(r.address.equals(p)&&m.bump===b&&m.marketId===0&&m.class===6&&m.maxAgeSecs===15&&m.status<=2&&m.sessionCount<=6&&eq(m.feedId,new Uint8Array([201,151,6,144,203,143,132,204,242,128,21,1,136,51,170,115,202,53,102,23,123,82,168,90,182,241,133,147,228,95,101,200])));return m;
 }
 prepare(r:ActionRequest,actor:PublicKey,s:Snapshots,cu:number):ActionPlan{
  ck(Number.isInteger(cu)&&cu>0&&cu<=1400000&&Object.hasOwn(actionSpecs,r.kind));
  ck(Object.keys(r).every(k=>["kind","batchBytes","markets","reason","claims"].includes(k)));
  const st=this.state(s),a=st.account,now=s.chainTime,journal=r.kind==="post_journal"||r.kind==="report_fail",batchBytes=r.batchBytes??new Uint8Array(),markets=r.markets??[],reason=r.reason??0,claims=r.claims??[];
  ck(Number.isInteger(reason)&&reason>=0&&reason<=255);ck(journal||batchBytes.length===0);ck(journal||markets.length===0);
  ck(["report_fail","reject_pass"].includes(r.kind)||reason===0);ck(r.kind==="settle_claims"||claims.length===0);
  const required=["post_journal","report_fail","confirm_pass","reject_pass","touch_activity"].includes(r.kind)?evaluator():["request_advance","cancel_pass","release_account"].includes(r.kind)?this.#trader:actor;
  ck(actor.equals(required));const active=()=>ck(a.status===0&&a.held===0);
  switch(r.kind){
   case"request_advance":active();passFields(a);ck(st.config.paused===0&&a.passPending===0&&a.tightOn===0);break;
   case"confirm_pass":active();passFields(a);ck(a.passPending===1);break;
   case"reject_pass":active();ck(a.passPending===1&&reason<=3);break;
   case"cancel_pass":active();ck(a.passPending===1&&now-a.passRequestedAt>=3600n);break;
   case"touch_activity":case"release_account":ck(a.status===0);break;
   case"finalize_pass":{
    active();passFields(a);ck(st.config.paused===0&&a.passPending===2&&a.phase>=2&&st.registry.active);
    ck(now>=a.passProposedAt+BigInt(st.config.passDelaySecs)&&a.passProposedAt+BigInt(st.config.passDelaySecs)<1n<<63n);
    ck(st.trader.payoutCount<st.registry.maxPayoutCount&&a.nextRequestId===st.trader.payoutCount+1n);
    const windowEnd=st.config.windowStart+BigInt(st.config.windowSecs);ck(windowEnd>=-(1n<<63n)&&windowEnd<1n<<63n);
    const base=now>=windowEnd?0n:st.config.windowTotal;
    ck(base+payout(this.#size)<=st.config.maxPayoutPerWindow);break;
   }
   case"post_journal":case"report_fail":{
    active();ck(a.passPending===0&&st.config.paused===0&&batchBytes.length<=8192&&markets.length<=8);
    ck(markets.every((m,i)=>Number.isInteger(m)&&m>=0&&m<21&&(i===0||markets[i-1]!<m)));
    const b=decodeJournalBatch(batchBytes);ck(b.firstSeq===a.seq+1n&&a.seq<(1n<<64n)-1n&&eq(b.prevHash,a.journalHash));
    ck(b.events.filter(e=>e.type==="Meta").length===1);
    const last=b.events.at(-1);ck(last?.type==="Meta");if(last?.type!=="Meta")throw new DecodeError("InvalidValue");
    ck(last.engineVersion===1&&last.time>=a.lastBatchTime&&last.time<=now+2n&&now+2n<1n<<63n);
    let fail:number|undefined;
    for(const e of b.events){
     if(e.type==="Fill"||e.type==="Close"||e.type==="Fee")ck(markets.includes(e.market));
     if(e.type==="Fail"){ck(fail===undefined);fail=e.reason;}
    }
    ck(r.kind==="report_fail"?(reason<=1&&fail===reason):fail===undefined);break;
   }
   case"begin_heartbeat":ck(!st.vault.cycleActive&&st.vault.openClaimsCount>0n);if(st.vault.cycleStartedAt!==0n)ck(now>=st.vault.cycleStartedAt+432000n&&st.vault.cycleStartedAt+432000n<1n<<63n);break;
   case"settle_claims":
    ck(st.vault.cycleActive&&claims.length>=1&&claims.length<=6&&new Set(claims.map(x=>x.address.toBase58())).size===claims.length);
    for(const record of claims){const c=this.decodeClaim(record);ck(c.owed>0n&&c.createdInCycle<st.vault.cycleId&&c.lastSettledCycle!==st.vault.cycleId);}break;
   case"finalize_heartbeat":ck(st.vault.cycleActive&&st.vault.cycleProcessedCount===st.vault.cycleEligibleCount);break;
   case"reconcile_product":break;
  }
  const slots:Record<string,PublicKey>={trader:this.#trader,evaluator:evaluator(),payer:actor,caller:actor,trading_account:this.accountAddress(),config:this.#base.config()[0],ruleset:this.#base.ruleset()[0],wallet:this.#base.wallet(this.#trader)[0],sector_authority:this.#base.sectorAuthority()[0],vault_program:vault(),product_registry:this.#base.registry()[0],vault_trader_state:this.#base.traderState(this.#trader,this.#id)[0],vault_state:this.#base.vaultState()[0],payout_claim:this.claimAddress(a.nextRequestId)[0],payout_tally:PublicKey.findProgramAddressSync([new TextEncoder().encode("payout_tally")],lev())[0],system_program:PublicKey.default,token_program:token(),event_authority:this.#base.eventAuthority()[0],program:lev(),usdc_mint:key("usdcMint"),usdt_mint:key("usdtMint"),usdc_pool:key("usdcPool"),usdt_pool:key("usdtPool")};
  const definition=actionSpecs[r.kind],chunks=[Buffer.from(definition.discriminator)];
  if(journal){const len=Buffer.alloc(4);len.writeUInt32LE(batchBytes.length);chunks.push(len,Buffer.from(batchBytes));}
  if(r.kind==="report_fail"||r.kind==="reject_pass")chunks.push(Buffer.from([reason]));
  if(r.kind==="reconcile_product")chunks.push(Buffer.from(lev().toBytes()));
  const keys=definition.accounts.map(([name,isSigner,isWritable])=>{const pubkey=slots[name];if(!pubkey)throw new DecodeError("InvalidValue");return{pubkey,isSigner,isWritable};});
  if(journal)for(const m of markets){const b=new Uint8Array(2);new DataView(b.buffer).setUint16(0,m,true);keys.push({pubkey:PublicKey.findProgramAddressSync([new TextEncoder().encode("market"),b],lev())[0],isSigner:false,isWritable:false});}
  if(r.kind==="settle_claims")for(const c of claims)keys.push(...[c.address,this.#base.tokenAccount(this.#trader,"usdc"),this.#base.tokenAccount(this.#trader,"usdt")].map(pubkey=>({pubkey,isSigner:false,isWritable:true})));
  return{instruction:new TransactionInstruction({programId:definition.program==="lev"?lev():vault(),keys,data:Buffer.concat(chunks)}),requiredSigner:new PublicKey(actor.toBytes()),computeUnitLimit:cu,observedSlot:s.observedSlot};
 }
 validateInstruction(r:ActionRequest,actor:PublicKey,s:Snapshots,cu:number,ix:TransactionInstruction):void{ck(sameInstruction(this.prepare(r,actor,s,cu).instruction,ix));}
 compile(r:ActionRequest,actor:PublicKey,s:Snapshots,cu:number,blockhash:string,priority?:bigint):UnsignedTransactionResult{
  ck(typeof blockhash==="string"&&new PublicKey(blockhash).toBase58()===blockhash);if(priority!==undefined)u64(priority);
  const p=this.prepare(r,actor,s,cu),instructions=[ComputeBudgetProgram.setComputeUnitLimit({units:cu})];
  if(priority!==undefined)instructions.push(ComputeBudgetProgram.setComputeUnitPrice({microLamports:priority}));instructions.push(p.instruction);
  const message=new TransactionMessage({payerKey:actor,recentBlockhash:blockhash,instructions}).compileToLegacyMessage();
  const serializedMessage=new Uint8Array(message.serialize()),unsignedTransaction=new VersionedTransaction(message).serialize();ck(unsignedTransaction.length<=1232);
  return{message,serializedMessage,unsignedTransaction,requiredSigners:message.staticAccountKeys.slice(0,message.header.numRequiredSignatures),transactionSize:unsignedTransaction.length,computeUnitLimit:cu,format:"legacy"};
 }
 decodeQueuedReceipt(program:PublicKey,data:Uint8Array,phase:number,requestId:bigint):QueuedClaim{
  if(!program.equals(lev()))throw new DecodeError("WrongOwner");if(data.length!==98)throw new DecodeError("InvalidLength");const r=new Reader(data);
  if(!r.matches([228,69,165,46,81,203,154,29])||!r.matches([217,131,13,241,233,18,228,15]))throw new DecodeError("InvalidDiscriminator");
  const v=readPassFinalized(r);r.finish();u64(requestId);
  ck(Number.isInteger(phase)&&phase>=2&&phase<=5&&requestId>0n&&v.account.equals(this.accountAddress())&&v.phase===phase&&v.requestId===requestId&&v.amount===payout(this.#size)&&v.toPhase===(phase===5?0:phase+1));
  return{address:this.claimAddress(requestId)[0],requestId,amount:v.amount,phase,toPhase:v.toPhase,time:v.time};
 }
 /** Evidence admission/finality and completeness of the inner list are caller responsibilities. */
 mapSettlementHistory(e:SettlementEvidence):SettlementHistory{
  const p=e.provenance;u64(p.slot);signed(p.blockTime);if(e.cycleId!==null)u64(e.cycleId);
  ck(p.finalized===true&&p.succeeded===true&&p.slot>0n&&p.signature.length===64&&p.signature.some(x=>x!==0)&&p.rawTransactionSha256.length===32&&p.rawTransactionSha256.some(x=>x!==0)&&(e.cycleId===null||e.cycleId>0n)&&Number.isSafeInteger(e.outerIndex)&&e.outerIndex>=0&&e.outerIndex<=4294967295);
  ck(e.queued.address.equals(this.claimAddress(e.queued.requestId)[0])&&e.queued.requestId>0n&&e.queued.amount===payout(this.#size)&&Number.isInteger(e.queued.phase)&&e.queued.phase>=2&&e.queued.phase<=5&&e.queued.toPhase===(e.queued.phase===5?0:e.queued.phase+1));
  signed(e.queued.time);ck(e.queued.time<=p.blockTime);
  let before=e.queued.amount;let creation:bigint|undefined;
  if(e.claimBefore){const c=this.decodeClaim(e.claimBefore);ck(e.cycleId!==null&&c.requestId===e.queued.requestId&&c.createdInCycle<e.cycleId&&c.lastSettledCycle!==e.cycleId);before=c.owed;creation=c.createdInCycle;}
  ck(before>0n&&before<=e.queued.amount);let after=0n;
  if(e.claimAfter){const c=this.decodeClaim(e.claimAfter);ck(e.cycleId!==null&&c.requestId===e.queued.requestId&&c.createdInCycle<e.cycleId&&c.lastSettledCycle===e.cycleId&&c.owed>0n&&c.owed<=before&&(creation===undefined||c.createdInCycle===creation));after=c.owed;}
  const def=actionSpecs.settle_claims,keys=[e.caller,key("vaultState"),key("usdcMint"),key("usdtMint"),key("usdcPool"),key("usdtPool"),token()];
  const metas=def.accounts.map(([,isSigner,isWritable],i)=>({pubkey:keys[i]!,isSigner,isWritable}));
  metas.push(...[e.queued.address,this.#base.tokenAccount(this.#trader,"usdc"),this.#base.tokenAccount(this.#trader,"usdt")].map(pubkey=>({pubkey,isSigner:false,isWritable:true})));
  ck(sameInstruction(e.settleInstruction,new TransactionInstruction({programId:vault(),keys:metas,data:Buffer.from(def.discriminator)}))&&e.transfers.length<=2);
  const totals=[0n,0n];
  for(const t of e.transfers){
   const ix=t.instruction;ck(t.outerIndex===e.outerIndex&&t.stackHeight===2&&ix.programId.equals(token())&&ix.data.length===10&&ix.data[0]===12&&ix.data[9]===6&&ix.keys.length===4);
   const k=ix.keys.map(x=>x.pubkey),index=k[0]!.equals(key("usdcPool"))&&k[1]!.equals(key("usdcMint"))?0:k[0]!.equals(key("usdtPool"))&&k[1]!.equals(key("usdtMint"))?1:-1;ck(index>=0);
   ck(k[2]!.equals(this.#base.tokenAccount(this.#trader,index===0?"usdc":"usdt"))&&k[3]!.equals(key("vaultState"))&&totals[index]===0n);
   const amount=new DataView(ix.data.buffer,ix.data.byteOffset,ix.data.byteLength).getBigUint64(1,true);ck(amount>0n);totals[index]=amount;
  }
  const paid=totals[0]!+totals[1]!;ck(paid<(1n<<64n)&&paid===before-after);
  return{profileId:PROFILE_ID,account:this.accountAddress(),trader:new PublicKey(this.#trader.toBytes()),claim:new PublicKey(e.queued.address.toBytes()),requestId:e.queued.requestId,cycleId:e.cycleId,owedBefore:before,owedAfter:after,paidUsdc:totals[0]!,paidUsdt:totals[1]!,outcome:after===0n?"ClosedPaid":paid===0n?"ProcessedUnpaid":"Partial",signature:new Uint8Array(p.signature),slot:p.slot,blockTime:p.blockTime,rawTransactionSha256:new Uint8Array(p.rawTransactionSha256),outerIndex:e.outerIndex};
 }
}
