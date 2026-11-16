// Official Solana/accepted IDL oracle, no SDK imports.
import {readFileSync} from "node:fs";
import {PublicKey,TransactionInstruction,ComputeBudgetProgram,TransactionMessage,VersionedTransaction} from "@solana/web3.js";
const d=JSON.parse(readFileSync("compatibility/p30-descriptor.json","utf8")),spec=JSON.parse(readFileSync("compatibility/p30-actions-spec.json","utf8"));
const t=x=>Buffer.from(x),pk=x=>new PublicKey(x),u16=n=>{const b=Buffer.alloc(2);b.writeUInt16LE(n);return b},u64=n=>{const b=Buffer.alloc(8);b.writeBigUInt64LE(BigInt(n));return b};
const derive=(s,id)=>{const[p,bump]=PublicKey.findProgramAddressSync(s,pk(id));return{address:p.toBase58(),bump}};
const trader="7urBRSkXz6jAoz7j4QnVjgWWVLUxV6nzjZxNEWhxkLeF",id=0n,lev=d.levProgramId,vault=d.vaultProgramId;
const account=derive([t("acct"),pk(trader).toBytes(),u64(id)],lev),state=derive([t("trader_state"),pk(lev).toBytes(),pk(trader).toBytes(),u64(id)],vault),claim=n=>derive([t("payout_claim"),pk(state.address).toBytes(),u64(n)],vault);
const ata=(wallet,mint)=>derive([pk(wallet).toBytes(),pk("TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA").toBytes(),pk(mint).toBytes()],"ATokenGPvbdGVxr1b2hvZbsiqW5xWH25efTNsLJA8knL").address;
const details={account,state,claims:Array.from({length:7},(_,i)=>claim(i+1)),btc:derive([t("market"),u16(0)],lev),tally:derive([t("payout_tally")],lev),trader,usdcAta:ata(trader,d.usdcMint),usdtAta:ata(trader,d.usdtMint)};
const input=JSON.parse(readFileSync(0,"utf8"));if(!input.cases){process.stdout.write(JSON.stringify(details));process.exit();}
const cases=input.cases.map(c=>{
 const a=c.actor,slots={trader,evaluator:"9kSc8VXbUgRKwxcVaqBPnraZzE5eLT2cGP8bcqy7Kpb7",payer:a,caller:a,trading_account:account.address,config:d.config,ruleset:d.ruleset,wallet:derive([t("wallet"),pk(trader).toBytes()],lev).address,sector_authority:derive([t("setl8_sector_authority")],lev).address,vault_program:vault,product_registry:d.registry,vault_trader_state:state.address,vault_state:d.vaultState,payout_claim:claim(1).address,payout_tally:details.tally.address,system_program:"11111111111111111111111111111111",token_program:"TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA",event_authority:derive([t("__event_authority")],lev).address,program:lev,usdc_mint:d.usdcMint,usdt_mint:d.usdtMint,usdc_pool:d.usdcPool,usdt_pool:d.usdtPool};
 const def=spec[c.kind],metas=def.accounts.map(([n,s,w])=>({pubkey:slots[n],isSigner:s,isWritable:w})),chunks=[Buffer.from(def.discriminator)];
 if(c.kind==="post_journal"||c.kind==="report_fail"){const b=Buffer.from(c.batchHex,"hex"),len=Buffer.alloc(4);len.writeUInt32LE(b.length);chunks.push(len,b);for(const m of c.markets)metas.push({pubkey:derive([t("market"),u16(m)],lev).address,isSigner:false,isWritable:false});}
 if(c.kind==="reject_pass"||c.kind==="report_fail")chunks.push(Buffer.from([c.reason]));
 if(c.kind==="reconcile_product")chunks.push(pk(lev).toBuffer());
 if(c.kind==="settle_claims")for(const r of c.claims)for(const pubkey of [r.address,details.usdcAta,details.usdtAta])metas.push({pubkey,isSigner:false,isWritable:true});
 const program=def.program==="lev"?lev:vault,data=Buffer.concat(chunks),ix=new TransactionInstruction({programId:pk(program),keys:metas.map(x=>({...x,pubkey:pk(x.pubkey)})),data});
 const msg=new TransactionMessage({payerKey:pk(a),recentBlockhash:new PublicKey(new Uint8Array(32).fill(7)).toBase58(),instructions:[ComputeBudgetProgram.setComputeUnitLimit({units:c.cuLimit}),ix]}).compileToLegacyMessage();
 return{...c,expected:{program,data:data.toString("hex"),metas,packetSize:new VersionedTransaction(msg).serialize().length}};
});
process.stdout.write(JSON.stringify({details,cases}));
