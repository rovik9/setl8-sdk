import { Buffer } from "buffer";
import { PublicKey, TransactionInstruction, ComputeBudgetProgram, TransactionMessage, VersionedTransaction } from "@solana/web3.js";
import { expectedDescriptor as tuple } from "./p30-descriptor.js";
import { Reader, DecodeError } from "./wire.js";
import { lifecycleProtocol, readTradingAccount, readWalletProfile, type TradingAccount, type WalletProfile } from "./lifecycle-generated.js";
import { readSectorConfig, readRuleSet, readOpened, extendedProtocol, type SectorConfig, type RuleSet, type Opened } from "./extended-generated.js";
import { readProductRegistry, readTraderState, readVaultState, type ProductRegistry, type TraderState, type VaultState } from "./bindings-vault.js";
import { protocol } from "./generated.js";
import { deriveAssociatedTokenAccount } from "./vault.js";
import type { UnsignedInstructionPlan } from "./lifecycle.js";
import type { UnsignedTransactionResult } from "./transaction.js";

export const PROFILE_ID = "p30-devnet-2026-10-31-v1";
export const COMPUTE_UNIT_LIMIT = 400000;
export type Descriptor = Readonly<Record<string, string>>;
export type TestMint = "usdc" | "usdt";
export interface PurchaseInput { readonly trader: PublicKey; readonly nextChallengeId: bigint; readonly tierIndex: number; readonly mint: TestMint; }
export interface ReceiptExpectation { readonly purchase: PurchaseInput; readonly sizeS: bigint; readonly genesisHash: Uint8Array; }
/** Exact historical public tuple. This does not attest fresh RPC or current deployed code. */
export function reviewedDescriptor(): Descriptor { return Object.freeze({ ...tuple }); }
const key = (name: keyof typeof tuple) => new PublicKey(tuple[name]);
const lev = () => key("levProgramId"), vault = () => key("vaultProgramId");
const text = (x: string) => new TextEncoder().encode(x);
function u64(x: bigint): Uint8Array {
  if (typeof x !== "bigint" || x < 0n || x > (1n << 64n)-1n) throw new DecodeError("InvalidValue");
  const b = new Uint8Array(8); new DataView(b.buffer).setBigUint64(0,x,true); return b;
}
function same(a: Uint8Array, b: Uint8Array): boolean { return a.length === b.length && a.every((x,i)=>x===b[i]); }
function identity(address: PublicKey,bump: number,expected: [PublicKey,number]): void {
  if (!address.equals(expected[0])) throw new DecodeError("InvalidAddress");
  if (bump !== expected[1]) throw new DecodeError("InvalidBump");
}
function header(owner: PublicKey,program: PublicKey,data: Uint8Array,length: number,disc: readonly number[]): Reader {
  if (!owner.equals(program)) throw new DecodeError("WrongOwner");
  if (!(data instanceof Uint8Array) || data.length !== length) throw new DecodeError("InvalidLength");
  const r=new Reader(data); if (!r.matches(disc)) throw new DecodeError("InvalidDiscriminator"); return r;
}
function validateDescriptor(value: unknown): void {
  if (value === null || typeof value !== "object" || Array.isArray(value)) throw new DecodeError("InvalidValue");
  if (Object.getPrototypeOf(value)!==Object.prototype && Object.getPrototypeOf(value)!==null) throw new DecodeError("InvalidValue");
  const names=Reflect.ownKeys(value);
  if (names.length!==Object.keys(tuple).length) throw new DecodeError("InvalidValue");
  for (const [name,expected] of Object.entries(tuple)) {
    const field=Object.getOwnPropertyDescriptor(value,name);
    if (!field || !("value" in field) || field.value!==expected) throw new DecodeError("InvalidValue");
  }
}
/** Bounded unsigned purchase/read API. The caller owns fresh admission, quote and finality checks. */
export class Context {
  constructor(descriptor: unknown) {
    validateDescriptor(descriptor);
    if (!this.config()[0].equals(key("config")) || !this.ruleset()[0].equals(key("ruleset")) ||
        !this.registry()[0].equals(key("registry")) || !this.vaultState()[0].equals(key("vaultState")) ||
        !this.pool("usdc")[0].equals(key("usdcPool")) || !this.pool("usdt")[0].equals(key("usdtPool"))) throw new DecodeError("InvalidAddress");
    Object.freeze(this);
  }
  wallet(trader: PublicKey): [PublicKey,number] { return PublicKey.findProgramAddressSync([text("wallet"),trader.toBytes()],lev()); }
  tradingAccount(trader: PublicKey,id: bigint): [PublicKey,number] { return PublicKey.findProgramAddressSync([text("acct"),trader.toBytes(),u64(id)],lev()); }
  traderState(trader: PublicKey,id: bigint): [PublicKey,number] { return PublicKey.findProgramAddressSync([text("trader_state"),lev().toBytes(),trader.toBytes(),u64(id)],vault()); }
  config(): [PublicKey,number] { return PublicKey.findProgramAddressSync([text("config")],lev()); }
  ruleset(): [PublicKey,number] { return PublicKey.findProgramAddressSync([text("ruleset"),new Uint8Array([1,0])],lev()); }
  registry(): [PublicKey,number] { return PublicKey.findProgramAddressSync([text("product_registry"),lev().toBytes()],vault()); }
  vaultState(): [PublicKey,number] { return PublicKey.findProgramAddressSync([text("vault_state"),key("vaultAdminA").toBytes(),key("vaultAdminB").toBytes()],vault()); }
  mint(mint: TestMint): PublicKey {
    if (mint!=="usdc" && mint!=="usdt") throw new DecodeError("InvalidValue");
    return key(mint==="usdc"?"usdcMint":"usdtMint");
  }
  pool(mint: TestMint): [PublicKey,number] { return PublicKey.findProgramAddressSync([text("pool"),key("vaultState").toBytes(),this.mint(mint).toBytes()],vault()); }
  sectorAuthority(): [PublicKey,number] { return PublicKey.findProgramAddressSync([text("setl8_sector_authority")],lev()); }
  eventAuthority(): [PublicKey,number] { return PublicKey.findProgramAddressSync([text("__event_authority")],lev()); }
  tokenAccount(wallet: PublicKey,mint: TestMint): PublicKey { return deriveAssociatedTokenAccount(wallet,this.mint(mint))[0]; }
  buildOpenAccount(input: PurchaseInput): TransactionInstruction {
    u64(input.nextChallengeId);
    if (!Number.isSafeInteger(input.tierIndex) || input.tierIndex<0 || input.tierIndex>=10) throw new DecodeError("InvalidValue");
    const ro=(pubkey: PublicKey)=>({pubkey,isSigner:false,isWritable:false});
    const rw=(pubkey: PublicKey,isSigner=false)=>({pubkey,isSigner,isWritable:true});
    const trader=new PublicKey(input.trader.toBytes());
    return new TransactionInstruction({ programId:lev(),keys:[
      rw(trader,true),rw(trader,true),ro(this.config()[0]),ro(this.ruleset()[0]),rw(this.wallet(trader)[0]),
      rw(this.tradingAccount(trader,input.nextChallengeId)[0]),ro(this.sectorAuthority()[0]),ro(vault()),rw(this.registry()[0]),
      rw(this.traderState(trader,input.nextChallengeId)[0]),ro(this.vaultState()[0]),rw(this.tokenAccount(trader,input.mint)),
      ro(this.mint(input.mint)),rw(this.pool(input.mint)[0]),rw(this.tokenAccount(key("vaultSl8Wallet"),input.mint)),
      rw(this.tokenAccount(key("feeWallet"),input.mint)),ro(new PublicKey("TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA")),
      ro(new PublicKey("11111111111111111111111111111111")),ro(this.eventAuthority()[0]),ro(lev())],
      data:Buffer.from([...extendedProtocol.instructions.open_account.discriminator,input.tierIndex]) });
  }
  /** Exact instruction-level metas. Compiled message union privileges can be stronger. */
  validatePurchaseInstruction(input: PurchaseInput,instruction: TransactionInstruction): void {
    const expected=this.buildOpenAccount(input);
    if (!instruction.programId.equals(expected.programId) || !same(instruction.data,expected.data) ||
        instruction.keys.length!==expected.keys.length || expected.keys.some((x,i)=>{
          const got=instruction.keys[i];return !got || !got.pubkey.equals(x.pubkey) || got.isSigner!==x.isSigner || got.isWritable!==x.isWritable;
        })) throw new DecodeError("InvalidValue");
  }
  buildOpenAccountPlan(input: PurchaseInput): UnsignedInstructionPlan {
    return {instructions:[ComputeBudgetProgram.setComputeUnitLimit({units:COMPUTE_UNIT_LIMIT}),this.buildOpenAccount(input)],requiredSigners:[new PublicKey(input.trader.toBytes())],computeUnitLimit:COMPUTE_UNIT_LIMIT};
  }
  compilePurchase(input: PurchaseInput,recentBlockhash: string,priorityFeeMicroLamports?: bigint): UnsignedTransactionResult {
    if (typeof recentBlockhash!=="string" || new PublicKey(recentBlockhash).toBase58()!==recentBlockhash) throw new DecodeError("InvalidValue");
    if (priorityFeeMicroLamports!==undefined && (typeof priorityFeeMicroLamports!=="bigint" || priorityFeeMicroLamports<0n || priorityFeeMicroLamports>(1n<<64n)-1n)) throw new DecodeError("InvalidValue");
    const instructions=[ComputeBudgetProgram.setComputeUnitLimit({units:COMPUTE_UNIT_LIMIT})];
    if (priorityFeeMicroLamports!==undefined) instructions.push(ComputeBudgetProgram.setComputeUnitPrice({microLamports:priorityFeeMicroLamports}));
    instructions.push(this.buildOpenAccount(input));
    const message=new TransactionMessage({payerKey:input.trader,recentBlockhash,instructions}).compileToLegacyMessage();
    const serializedMessage=new Uint8Array(message.serialize()),unsignedTransaction=new VersionedTransaction(message).serialize();
    if (unsignedTransaction.length>1232) throw new DecodeError("InvalidLength");
    return {message,serializedMessage,unsignedTransaction,requiredSigners:message.staticAccountKeys.slice(0,message.header.numRequiredSignatures),transactionSize:unsignedTransaction.length,computeUnitLimit:COMPUTE_UNIT_LIMIT,format:"legacy"};
  }
  decodeWalletProfile(address: PublicKey,owner: PublicKey,data: Uint8Array): WalletProfile {
    const layout=lifecycleProtocol.types.WalletProfile;header(owner,lev(),data,layout.length,layout.discriminator);
    const v=readWalletProfile(data);identity(address,v.bump,this.wallet(v.trader));
    if (v.banned>1) throw new DecodeError("InvalidValue");return v;
  }
  decodeTradingAccount(address: PublicKey,owner: PublicKey,data: Uint8Array): TradingAccount {
    const layout=lifecycleProtocol.types.TradingAccount;header(owner,lev(),data,layout.length,layout.discriminator);
    const v=readTradingAccount(data);identity(address,v.bump,this.tradingAccount(v.trader,v.challengeId));
    if ([v.latch,v.flat,v.tightOn,v.held].some(x=>x>1) || v.status>3 || v.passPending>3 || v.phase<1 || v.phase>5) throw new DecodeError("InvalidValue");
    return v;
  }
  decodeSectorConfig(address: PublicKey,owner: PublicKey,data: Uint8Array): SectorConfig {
    const r=header(owner,lev(),data,270,extendedProtocol.types.SectorConfig.discriminator);
    const v=readSectorConfig(r);r.finish();identity(address,v.bump,this.config());
    if (v.paused>1 || !v.adminA.equals(key("levAdminA")) || !v.adminB.equals(key("levAdminB")) || !v.vaultProgram.equals(vault()) || !v.sl8Wallet.equals(key("feeWallet")) || v.currentRuleset!==1) throw new DecodeError("InvalidValue");return v;
  }
  decodeRuleSet(address: PublicKey,owner: PublicKey,data: Uint8Array): RuleSet {
    const r=header(owner,lev(),data,552,extendedProtocol.types.RuleSet.discriminator);
    const v=readRuleSet(r);r.finish();identity(address,v.bump,this.ruleset());
    if (v.version!==1 || v.tierCount<1 || v.tierCount>10 || v.ladderLen<1 || v.ladderLen>5) throw new DecodeError("InvalidValue");return v;
  }
  decodeProductRegistry(address: PublicKey,owner: PublicKey,data: Uint8Array): ProductRegistry {
    const r=header(owner,vault(),data,621,[111,200,47,24,234,152,75,133]);
    const v=readProductRegistry(r);identity(address,v.bump,this.registry());
    if (!v.productProgramId.equals(lev()) || v.resetPriceBps.length>8 || v.pauseReason>2) throw new DecodeError("InvalidValue");return v;
  }
  decodeTraderState(address: PublicKey,owner: PublicKey,data: Uint8Array): TraderState {
    const r=header(owner,vault(),data,115,[124,33,101,17,158,79,26,140]);
    const v=readTraderState(r);r.finish();
    if (!v.productProgramId.equals(lev())) throw new DecodeError("InvalidValue");
    identity(address,v.bump,this.traderState(v.traderWallet,v.challengeId));return v;
  }
  decodeVaultState(address: PublicKey,owner: PublicKey,data: Uint8Array): VaultState {
    const r=header(owner,vault(),data,290,extendedProtocol.types.VaultState.discriminator);
    const v=readVaultState(r);r.finish();identity(address,v.bump,this.vaultState());
    if (!v.usdcMint.equals(key("usdcMint")) || !v.usdtMint.equals(key("usdtMint")) || !v.usdcPool.equals(key("usdcPool")) || !v.usdtPool.equals(key("usdtPool")) || !v.sl8Wallet.equals(key("vaultSl8Wallet"))) throw new DecodeError("InvalidValue");return v;
  }
  /** Caller authenticates transaction success/finality and inner-instruction origin. */
  decodeOpenedReceipt(program: PublicKey,data: Uint8Array,expected: ReceiptExpectation): Opened {
    if (!program.equals(lev())) throw new DecodeError("WrongOwner");
    if (!(data instanceof Uint8Array) || data.length!==140) throw new DecodeError("InvalidLength");
    const r=new Reader(data);
    if (!r.matches(protocol.eventCpiTag) || !r.matches([166,172,97,9,77,76,189,109])) throw new DecodeError("InvalidDiscriminator");
    const v=readOpened(r);r.finish();this.buildOpenAccount(expected.purchase);u64(expected.sizeS);
    if (!(expected.genesisHash instanceof Uint8Array) || expected.genesisHash.length!==32) throw new DecodeError("InvalidValue");
    if (!v.account.equals(this.tradingAccount(expected.purchase.trader,expected.purchase.nextChallengeId)[0]) || !v.trader.equals(expected.purchase.trader) ||
        v.challengeId!==expected.purchase.nextChallengeId || v.tierIndex!==expected.purchase.tierIndex || v.phase!==1 || v.rulesetVersion!==1 ||
        v.sizeS!==expected.sizeS || !same(v.genesisHash,expected.genesisHash)) throw new DecodeError("InvalidValue");return v;
  }
}
