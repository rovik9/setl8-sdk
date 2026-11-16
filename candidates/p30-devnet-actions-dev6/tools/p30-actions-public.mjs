// Offline independent verification of the exact archived signed devnet receipts. No SDK imports/RPC.
import {readFileSync}from"node:fs";import{createHash,createPublicKey,verify}from"node:crypto";
import{PublicKey,VersionedTransaction,TransactionMessage}from"@solana/web3.js";
const sha=b=>createHash("sha256").update(b).digest("hex"),root="fixtures/p30-day2/",meta=JSON.parse(readFileSync(root+"provenance.json")),d=JSON.parse(readFileSync("compatibility/p30-descriptor.json"));
const assert=(v,m)=>{if(!v)throw Error(m)},read=(provider,label)=>{const r=meta.providers[provider][label],b=readFileSync(root+r.file);assert(sha(b)===r.sha256,"raw hash");return JSON.parse(b).result};
function decode58(s){let n=0n;for(const c of s)n=n*58n+BigInt("123456789ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz".indexOf(c));let h=n.toString(16);if(h.length%2)h="0"+h;const b=n===0n?Buffer.alloc(0):Buffer.from(h,"hex");return Buffer.concat([Buffer.alloc([...s].findIndex(c=>c!=="1")<0?s.length:[...s].findIndex(c=>c!=="1")),b]);}
const providers={};
for(const name of["solana","onfinality"]){
 assert(read(name,"genesis")===d.genesisHash,"genesis");
 const statuses=read(name,"statuses").value;assert(statuses.length===5&&statuses.every(s=>s&&s.err===null&&s.confirmationStatus==="finalized"),"finalized status");
 const receipts={};
 for(const label of["begin_heartbeat","finalize_heartbeat","finalize_pass","reconcile_product","settle_claims"]){
  const raw=read(name,label);assert(raw.meta.err===null,"transaction error");const packet=Buffer.from(raw.transaction[0],"base64"),tx=VersionedTransaction.deserialize(packet);
  assert(tx.version==="legacy"&&Buffer.from(tx.serialize()).equals(packet),"canonical packet");
  const message=tx.message.serialize();assert(tx.signatures.length===tx.message.header.numRequiredSignatures,"signer count");
  tx.signatures.forEach((signature,i)=>{const pubkey=tx.message.staticAccountKeys[i];const der=Buffer.concat([Buffer.from("302a300506032b6570032100","hex"),pubkey.toBuffer()]);assert(verify(null,message,createPublicKey({key:der,format:"der",type:"spki"}),signature),"Ed25519 public signature");});
  assert(tx.message.staticAccountKeys[0].toBase58()===d.feeWallet&&tx.signatures.length===1,"expected payer");
  assert(Buffer.from(tx.signatures[0]).equals(decode58(meta.signatures[label])),"requested signature");
  const plain=TransactionMessage.decompile(tx.message),outerIndex=plain.instructions.findIndex(ix=>ix.programId.toBase58()===(label==="finalize_pass"?d.levProgramId:d.vaultProgramId)&&ix.data.subarray(0,8).equals(createHash("sha256").update("global:"+label).digest().subarray(0,8)));
  assert(outerIndex>=0,"exact action discriminator/program");
  receipts[label]={slot:String(raw.slot),blockTime:String(raw.blockTime),packetSha256:sha(packet),packetHex:packet.toString("hex"),messageHex:Buffer.from(message).toString("hex"),signatures:tx.signatures.map((s,i)=>({pubkey:tx.message.staticAccountKeys[i].toBase58(),hex:Buffer.from(s).toString("hex")})),outerIndex,outer:{program:plain.instructions[outerIndex].programId.toBase58(),data:plain.instructions[outerIndex].data.toString("hex"),metas:plain.instructions[outerIndex].keys.map(k=>({pubkey:k.pubkey.toBase58(),isSigner:k.isSigner,isWritable:k.isWritable}))}};
 }
 providers[name]=receipts;
}
for(const label of Object.keys(providers.solana)){assert(providers.solana[label].slot===providers.onfinality[label].slot&&providers.solana[label].packetSha256===providers.onfinality[label].packetSha256,"operator agreement");}
const settle=read("solana","settle_claims"),raw=VersionedTransaction.deserialize(Buffer.from(settle.transaction[0],"base64")),keys=raw.message.staticAccountKeys;
const item=providers.solana.settle_claims,group=settle.meta.innerInstructions.find(x=>x.index===item.outerIndex);assert(group&&group.instructions.length===1,"one direct transfer");
const ix=group.instructions[0],data=decode58(ix.data),addresses=ix.accounts.map(i=>keys[i].toBase58());
const trader="7urBRSkXz6jAoz7j4QnVjgWWVLUxV6nzjZxNEWhxkLeF",claim="71ufTEdhUJ8j7HUuyKvLSFWgtxPiL55vX7GsjYuYjCpW";
const ata=mint=>PublicKey.findProgramAddressSync([new PublicKey(trader).toBytes(),new PublicKey("TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA").toBytes(),new PublicKey(mint).toBytes()],new PublicKey("ATokenGPvbdGVxr1b2hvZbsiqW5xWH25efTNsLJA8knL"))[0].toBase58();
assert(ix.stackHeight===2&&keys[ix.programIdIndex].toBase58()==="TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA"&&data.length===10&&data[0]===12&&data[9]===6,"transfer instruction");
assert(JSON.stringify(addresses)===JSON.stringify([d.usdcPool,d.usdcMint,ata(d.usdcMint),d.vaultState]),"pool/mint/ATA/authority");
const amount=data.readBigUInt64LE(1);assert(amount===200000000n,"amount");
const destIndex=keys.findIndex(k=>k.toBase58()===ata(d.usdcMint)),claimIndex=keys.findIndex(k=>k.toBase58()===claim);assert(claimIndex>=0&&item.outer.metas.some(x=>x.pubkey===claim)&&settle.meta.postBalances[claimIndex]===0,"claim closed");
const before=settle.meta.preTokenBalances.find(x=>x.accountIndex===destIndex),after=settle.meta.postTokenBalances.find(x=>x.accountIndex===destIndex);
assert(before.owner===trader&&after.owner===trader&&before.mint===d.usdcMint&&after.mint===d.usdcMint&&BigInt(after.uiTokenAmount.amount)-BigInt(before.uiTokenAmount.amount)===amount,"recipient balance delta");
const finalized=read("solana","finalize_pass"),ftx=VersionedTransaction.deserialize(Buffer.from(finalized.transaction[0],"base64"));let queueReceipt;
for(const group of finalized.meta.innerInstructions)for(const inner of group.instructions){const b=decode58(inner.data);if(ftx.message.staticAccountKeys[inner.programIdIndex].toBase58()===d.levProgramId&&b.subarray(0,16).equals(Buffer.from("e445a52e51cb9a1dd9830df1e912e40f","hex")))queueReceipt=b.toString("hex");}
assert(queueReceipt,"PassFinalized CPI");assert(Buffer.from(queueReceipt,"hex").length===98,"event length");
const output={classification:"actual-finalized-P30-A1-history-not-app-live-execution",providers:Object.keys(providers),receipts:providers.solana,originResultSha256:meta.origin_result_sha256,claim,cycleId:null,note:"Raw claim fields/cycle number were not archived; no fabricated claim snapshot. Null cycle is intentional.",trader,account:"A3ncHBKQRrRNKVaeH9WuhMmwZ22BNoKyeCFsxK6ZwpvU",queueReceipt,settlement:{amount:amount.toString(),before:before.uiTokenAmount.amount,after:after.uiTokenAmount.amount,claimPostLamports:"0",outerIndex:item.outerIndex,stackHeight:2,transfer:{program:"TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA",data:data.toString("hex"),metas:addresses.map(pubkey=>({pubkey,isSigner:false,isWritable:false}))}}};
process.stdout.write(JSON.stringify(output));
