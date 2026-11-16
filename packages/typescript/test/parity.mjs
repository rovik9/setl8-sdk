import { readFileSync } from "node:fs";
import { PublicKey } from "@solana/web3.js";
import * as sdk from "../dist/index.js";

const request = JSON.parse(readFileSync(0, "utf8"));
const config = sdk.createDevelopmentConfig({ interfaceId: sdk.protocol.interfaceId, cluster: "localnet", genesisHash: new Uint8Array(32).fill(7),
  levProgramId: new PublicKey(sdk.protocol.levProgramId), vaultProgramId: new PublicKey(sdk.protocol.vaultProgramId) });
const hex = bytes => Buffer.from(bytes).toString("hex");
const output = request.map(value => {
  const fields = value.fields;
  const order = { kind: Number(fields.kind), market: Number(fields.market), side: Number(fields.side),
    qty: BigInt(fields.qty), priceE12: BigInt(fields.priceE12), slE12: BigInt(fields.slE12), tpE12: BigInt(fields.tpE12),
    targetNonce: Number(fields.targetNonce), clientTime: BigInt(fields.clientTime) };
  const encoded = sdk.encodeOrder(order);
  const account = new Uint8Array(Buffer.from(value.account, "hex"));
  const trader = new PublicKey(account);
  const challengeId = BigInt(value.challengeId);
  const instruction = sdk.buildCancelPass(config, trader, challengeId);
  const [pda, bump] = sdk.deriveTradingAccount(config, trader, challengeId);
  const [eventAuthority, eventBump] = sdk.deriveEventAuthority(config);
  const event = sdk.decodePassCancelledCpi(config, config.levProgramId, new Uint8Array(Buffer.from(value.event, "hex")));
  return { order: hex(encoded), message: hex(sdk.signingMessage(account, Number(value.nonce), encoded)),
    pda: pda.toBase58(), bump, eventAuthority: eventAuthority.toBase58(), eventBump,
    instruction: { program: instruction.programId.toBase58(), data: hex(instruction.data),
      accounts: instruction.keys.map(meta => [meta.pubkey.toBase58(), meta.isSigner, meta.isWritable]) },
    event: { account: event.account.toBase58(), phase: event.phase, time: event.time.toString() } };
});
process.stdout.write(JSON.stringify(output));
