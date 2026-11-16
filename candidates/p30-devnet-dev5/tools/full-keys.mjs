import { readFileSync } from "node:fs";
import { PublicKey } from "@solana/web3.js";
process.stdout.write(JSON.stringify(JSON.parse(readFileSync(0,"utf8")).map(hex => ({hex,key:new PublicKey(Buffer.from(hex,"hex")).toBase58()}))));
