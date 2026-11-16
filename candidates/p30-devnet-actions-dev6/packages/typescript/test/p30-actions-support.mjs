import {PublicKey,TransactionInstruction} from '@solana/web3.js';
import {p30Actions,p30Devnet} from '../dist/index.js';
export const bytes=s=>new Uint8Array(Buffer.from(s,'hex'));
export const context=f=>new p30Actions.Context(p30Actions.reviewedDescriptor(),p30Devnet.reviewedDescriptor(),new PublicKey(f.details.trader),0n,2500000000n);
export const record=r=>({...r,address:new PublicKey(r.address),owner:new PublicKey(r.owner),data:bytes(r.data)});
export const snapshots=c=>({...Object.fromEntries(Object.entries(c.snapshots).map(([k,r])=>[k,record(r)])),chainTime:BigInt(c.chainTime),observedSlot:BigInt(c.observedSlot)});
export const request=c=>({kind:c.kind,batchBytes:bytes(c.batchHex),markets:c.markets,reason:c.reason,claims:c.claims.map(record)});
export const instruction=x=>new TransactionInstruction({programId:new PublicKey(x.program),data:Buffer.from(x.data,'hex'),keys:x.metas.map(m=>({...m,pubkey:new PublicKey(m.pubkey)}))});
export const normalIx=ix=>({program:ix.programId.toBase58(),data:Buffer.from(ix.data).toString('hex'),metas:ix.keys.map(m=>({...m,pubkey:m.pubkey.toBase58()}))});
export function evaluate(ctx,c){const actor=new PublicKey(c.actor),r=request(c),s=snapshots(c),plan=ctx.prepare(r,actor,s,c.cuLimit),tx=ctx.compile(r,actor,s,c.cuLimit,new PublicKey(new Uint8Array(32).fill(7)).toBase58());return{...normalIx(plan.instruction),packetSize:tx.transactionSize,packet:Buffer.from(tx.unsignedTransaction).toString('hex')};}
export function history(ctx,f,actual){
 const c=f.cases.find(c=>c.kind==='settle_claims'),r=actual?.receipts.settle_claims;
 const queued=ctx.decodeQueuedReceipt(new PublicKey(p30Devnet.reviewedDescriptor().levProgramId),bytes(actual?.queueReceipt??f.queueReceipt),2,1n);
 const transfer=actual?.settlement.transfer??{program:'TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA',data:'0c00c2eb0b0000000006',metas:[f.details.usdcAta].map(()=>null)};
 if(!actual)transfer.metas=[p30Devnet.reviewedDescriptor().usdcPool,p30Devnet.reviewedDescriptor().usdcMint,f.details.usdcAta,p30Devnet.reviewedDescriptor().vaultState].map(pubkey=>({pubkey,isSigner:false,isWritable:false}));
 return{provenance:{signature:r?bytes(r.signatures[0].hex):new Uint8Array(64).fill(1),slot:r?BigInt(r.slot):1n,blockTime:r?BigInt(r.blockTime):1793621995n,rawTransactionSha256:r?bytes(r.packetSha256):new Uint8Array(32).fill(2),succeeded:true,finalized:true},outerIndex:r?.outerIndex??1,caller:new PublicKey(c.actor),cycleId:actual?null:1n,queued,claimBefore:actual?undefined:record(f.claim),settleInstruction:instruction(actual?r.outer:c.expected),transfers:[{instruction:instruction(transfer),outerIndex:r?.outerIndex??1,stackHeight:2}]};
}
export function normalHistory(h){return Object.fromEntries(Object.entries(h).map(([k,v])=>[k,v instanceof PublicKey?v.toBase58():v instanceof Uint8Array?Buffer.from(v).toString('hex'):typeof v==='bigint'?v.toString():v]));}
