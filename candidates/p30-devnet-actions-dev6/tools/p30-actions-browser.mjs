import assert from'node:assert/strict';import{readFileSync}from'node:fs';import{createContext,runInContext}from'node:vm';import{TextEncoder,TextDecoder}from'node:util';import{webcrypto}from'node:crypto';import{build}from'esbuild';
const b=await build({entryPoints:['packages/typescript/src/index.ts'],bundle:true,platform:'browser',format:'iife',globalName:'Setl8',write:false,metafile:true,define:{'process.env.NODE_ENV':'"production"'},logLevel:'silent'});
assert(Object.keys(b.metafile.inputs).every(p=>!/fixtures|compatibility|tools\//.test(p)));
const c=createContext({TextEncoder,TextDecoder,crypto:webcrypto,fixture:readFileSync('fixtures/p30-actions-synthetic.json','utf8'),actual:readFileSync('fixtures/p30-day2/normalized.json','utf8')});runInContext(b.outputFiles[0].text,c);
runInContext(`
 const f=JSON.parse(fixture),a=JSON.parse(actual),key=s=>new Setl8.PublicKey(s),bytes=s=>new Uint8Array((s.match(/../g)??[]).map(x=>parseInt(x,16))),record=r=>({...r,address:key(r.address),owner:key(r.owner),data:bytes(r.data)});
 const ctx=new Setl8.p30Actions.Context(Setl8.p30Actions.reviewedDescriptor(),Setl8.p30Devnet.reviewedDescriptor(),key(f.details.trader),0n,2500000000n);
 for(const c of f.cases){const r={kind:c.kind,batchBytes:bytes(c.batchHex)||new Uint8Array(),markets:c.markets,reason:c.reason,claims:c.claims.map(record)},s={...Object.fromEntries(Object.entries(c.snapshots).map(([k,v])=>[k,record(v)])),observedSlot:BigInt(c.observedSlot),chainTime:BigInt(c.chainTime)};const p=ctx.prepare(r,key(c.actor),s,c.cuLimit);if(p.instruction.keys.length!==c.expected.metas.length)throw Error('metas');const tx=ctx.compile(r,key(c.actor),s,c.cuLimit,key(new Uint8Array(32).fill(7)).toBase58());if(tx.transactionSize!==c.expected.packetSize)throw Error('packet');}
 if(ctx.decodeBtcMarket(record(f.btc)).maxAgeSecs!==15)throw Error('BTC');
 if(ctx.decodeTally(record(f.tally)).requestedTotal!==200000000n)throw Error('tally');
 if(ctx.decodeQueuedReceipt(key(Setl8.p30Devnet.reviewedDescriptor().levProgramId),bytes(a.queueReceipt),2,1n).address.toBase58()!==a.claim)throw Error('actual event');
 const r=a.receipts.settle_claims,ix=x=>({programId:key(x.program),data:bytes(x.data),keys:x.metas.map(m=>({...m,pubkey:key(m.pubkey)}))});
 const h=ctx.mapSettlementHistory({provenance:{signature:bytes(r.signatures[0].hex),slot:BigInt(r.slot),blockTime:BigInt(r.blockTime),rawTransactionSha256:bytes(r.packetSha256),succeeded:true,finalized:true},outerIndex:r.outerIndex,caller:key(r.outer.metas[0].pubkey),cycleId:null,queued:ctx.decodeQueuedReceipt(key(Setl8.p30Devnet.reviewedDescriptor().levProgramId),bytes(a.queueReceipt),2,1n),settleInstruction:ix(r.outer),transfers:[{instruction:ix(a.settlement.transfer),outerIndex:r.outerIndex,stackHeight:2}]});
 if(h.paidUsdc!==200000000n||h.cycleId!==null||Setl8.p30Actions.historyToTransport(h).paidUsdc!=='200000000')throw Error('actual history');
 if(typeof process!=='undefined'||typeof Buffer!=='undefined')throw Error('Node globals');
`,c,{timeout:10000});
console.log('P30 actions browser PASS: 15 prepares/compiles, BTC/tally readers and actual queue event without Node globals or bundled fixtures.');
