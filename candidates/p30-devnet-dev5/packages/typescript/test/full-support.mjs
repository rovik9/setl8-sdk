import { PublicKey } from "@solana/web3.js";
import * as sdk from "../dist/index.js";
import { config } from "./extended-support.mjs";

export const bytes=value=>Buffer.from(value,"hex");
export function normalize(value) {
  if(value instanceof PublicKey)return value.toBase58();
  if(value instanceof Uint8Array)return Buffer.from(value).toString("hex");
  if(Array.isArray(value))return value.map(normalize);
  if(value&&typeof value==="object")return Object.fromEntries(Object.entries(value).map(([name,field])=>[name,normalize(field)]));
  return typeof value==="number"||typeof value==="bigint"?String(value):value;
}
const camel=value=>value.replace(/_([a-z])/g,(_,letter)=>letter.toUpperCase());
export function convert(kind,value,types) {
  if(kind==="pubkey")return new PublicKey(value);
  if(kind==="bytes")return bytes(value);
  if(kind==="u64"||kind==="i64")return BigInt(value);
  if(typeof kind==="string")return value;
  if(kind.array)return kind.array[0]==="u8"?bytes(value):value.map(item=>convert(kind.array[0],item,types));
  if(kind.vec)return value.map(item=>convert(kind.vec,item,types));
  const definition=types[kind.defined.name];
  if(definition.kind==="enum")return value;
  return Object.fromEntries(definition.fields.map(field=>[camel(field.name),convert(field.type,value[camel(field.name)],types)]));
}
export function instructionCase(fixture,schema) {
  const namespace=fixture.program==="lev"?sdk.levBindings:sdk.vaultBindings;
  const definition=schema[fixture.program].instructions.find(value=>value.name===fixture.name);
  const args=Object.fromEntries(definition.args.map(field=>[camel(field.name),convert(field.type,fixture.args[camel(field.name)],schema[fixture.program].types)]));
  const accounts=Object.fromEntries(Object.entries(fixture.accounts).map(([name,key])=>[name,new PublicKey(key)]));
  const options={adminApproval:fixture.approval,remainingAccounts:fixture.remaining.map(meta=>({...meta,pubkey:new PublicKey(meta.pubkey)}))};
  const method="build"+fixture.name.split("_").map(word=>word[0].toUpperCase()+word.slice(1)).join("")+"Instruction";
  const instruction=namespace[method](config,accounts,args,options);
  const decoded=namespace.decodeInstruction(config,instruction.programId,instruction.data);
  return {name:decoded.kind,args:normalize(decoded.args),data:instruction.data.toString("hex"),metas:instruction.keys.map(meta=>[meta.pubkey.toBase58(),meta.isSigner,meta.isWritable])};
}
export function accountCase(fixture) {return normalize(sdk.decodeVaultAccount(config,fixture.profile,new PublicKey(fixture.address),config.vaultProgramId,bytes(fixture.data)));}
