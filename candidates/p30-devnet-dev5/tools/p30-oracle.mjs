// Independent oracle: official Solana primitives + unchanged accepted IDL, no SDK imports.
import { readFileSync } from "node:fs";
import { PublicKey, TransactionInstruction, ComputeBudgetProgram, TransactionMessage, VersionedTransaction } from "@solana/web3.js";
const d=JSON.parse(readFileSync("compatibility/p30-descriptor.json","utf8"));
const idl=JSON.parse(readFileSync("fixtures/upstream/lev/idl.json","utf8"));
const definition=idl.instructions.find(x=>x.name==="open_account");
const pk=x=>new PublicKey(x),t=x=>Buffer.from(x),u16=x=>{const b=Buffer.alloc(2);b.writeUInt16LE(x);return b},u64=x=>{const b=Buffer.alloc(8);b.writeBigUInt64LE(BigInt(x));return b};
const derive=(s,p)=>{const[a,b]=PublicKey.findProgramAddressSync(s,pk(p));return{address:a.toBase58(),bump:b}};
const ata=(owner,mint)=>derive([pk(owner).toBytes(),pk("TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA").toBytes(),pk(mint).toBytes()],"ATokenGPvbdGVxr1b2hvZbsiqW5xWH25efTNsLJA8knL").address;
const cases=JSON.parse(readFileSync(0,"utf8")).map(input=>{
 const trader=input.trader??new PublicKey(Buffer.from(input.traderHex,"hex")).toBase58(),mint=d[input.mint==="usdc"?"usdcMint":"usdtMint"];
 const pdas={wallet:derive([t("wallet"),pk(trader).toBytes()],d.levProgramId),tradingAccount:derive([t("acct"),pk(trader).toBytes(),u64(input.challengeId)],d.levProgramId),traderState:derive([t("trader_state"),pk(d.levProgramId).toBytes(),pk(trader).toBytes(),u64(input.challengeId)],d.vaultProgramId),
 config:derive([t("config")],d.levProgramId),ruleset:derive([t("ruleset"),u16(1)],d.levProgramId),registry:derive([t("product_registry"),pk(d.levProgramId).toBytes()],d.vaultProgramId),
 vaultState:derive([t("vault_state"),pk(d.vaultAdminA).toBytes(),pk(d.vaultAdminB).toBytes()],d.vaultProgramId),
 sectorAuthority:derive([t("setl8_sector_authority")],d.levProgramId),eventAuthority:derive([t("__event_authority")],d.levProgramId),pool:derive([t("pool"),pk(d.vaultState).toBytes(),pk(mint).toBytes()],d.vaultProgramId)};
 const slots={trader,payer:trader,config:pdas.config.address,ruleset:pdas.ruleset.address,wallet:pdas.wallet.address,trading_account:pdas.tradingAccount.address,sector_authority:pdas.sectorAuthority.address,vault_program:d.vaultProgramId,product_registry:pdas.registry.address,vault_trader_state:pdas.traderState.address,vault_state:pdas.vaultState.address,trader_token_account:ata(trader,mint),mint,pool_token_account:pdas.pool.address,vault_sl8_token_account:ata(d.vaultSl8Wallet,mint),fee_token_account:ata(d.feeWallet,mint),token_program:"TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA",system_program:"11111111111111111111111111111111",event_authority:pdas.eventAuthority.address,program:d.levProgramId};
 const metas=definition.accounts.map(a=>({pubkey:slots[a.name],isSigner:!!a.signer,isWritable:!!a.writable}));
 const data=Buffer.from([...definition.discriminator,input.tierIndex]);
 const ix=new TransactionInstruction({programId:pk(d.levProgramId),keys:metas.map(x=>({...x,pubkey:pk(x.pubkey)})),data});
 const instructions=[ComputeBudgetProgram.setComputeUnitLimit({units:400000})];
 if(input.priorityFee!==null)instructions.push(ComputeBudgetProgram.setComputeUnitPrice({microLamports:BigInt(input.priorityFee)}));
 instructions.push(ix);
 const message=new TransactionMessage({payerKey:pk(trader),recentBlockhash:new PublicKey(new Uint8Array(32).fill(7)).toBase58(),instructions}).compileToLegacyMessage();
 return {...input,trader,pdas,data:data.toString("hex"),metas,packetSize:new VersionedTransaction(message).serialize().length};
});
process.stdout.write(JSON.stringify(cases));
