import { readFileSync } from "node:fs";
import * as sdk from "../dist/index.js";

const config = sdk.createDevelopmentConfig({ interfaceId: sdk.protocol.interfaceId, cluster: "localnet", genesisHash: new Uint8Array(32).fill(7),
  levProgramId: new sdk.PublicKey(sdk.protocol.levProgramId), vaultProgramId: new sdk.PublicKey(sdk.protocol.vaultProgramId) });
const bytes = text => Uint8Array.from(Buffer.from(text, "hex"));
const hex = data => Buffer.from(data).toString("hex");
const normalize = value => Object.fromEntries(Object.entries(value).map(([key, field]) => [key,
  field instanceof sdk.PublicKey ? hex(field.toBytes()) : field instanceof Uint8Array ? hex(field) : field.toString()]));
const instruction = value => ({ program: value.programId.toBase58(), data: hex(value.data), accounts: value.keys.map(meta => [meta.pubkey.toBase58(), meta.isSigner, meta.isWritable]) });
const output = JSON.parse(readFileSync(0, "utf8")).map(value => {
  const trader = new sdk.PublicKey(bytes(value.trader));
  const challenge = BigInt(value.challengeId);
  const trading = sdk.decodeTradingAccount(config, new sdk.PublicKey(value.pdas.tradingAccount.address), config.levProgramId, bytes(value.tradingAccount.data));
  const wallet = sdk.decodeWalletProfile(config, new sdk.PublicKey(value.pdas.wallet.address), config.levProgramId, bytes(value.walletProfile.data));
  const requested = sdk.decodePassRequestedCpi(config, config.levProgramId, bytes(value.passRequested.data));
  const abandoned = sdk.decodeAccountAbandonedCpi(config, config.levProgramId, bytes(value.accountAbandoned.data));
  const plan = sdk.buildReleaseAccountPlan(config, trader, challenge);
  const pdas = Object.fromEntries([
    ["tradingAccount", sdk.deriveTradingAccount(config, trader, challenge)], ["wallet", sdk.deriveWalletProfile(config, trader)],
    ["config", sdk.deriveSectorConfig(config)], ["sectorAuthority", sdk.deriveSectorAuthority(config)],
    ["productRegistry", sdk.deriveProductRegistry(config)], ["vaultTraderState", sdk.deriveVaultTraderState(config, trader, challenge)],
    ["eventAuthority", sdk.deriveEventAuthority(config)],
  ].map(([name, [address, bump]]) => [name, { address: address.toBase58(), bump }]));
  return { tradingAccount: normalize(trading), walletProfile: normalize(wallet), passRequested: normalize(requested), accountAbandoned: normalize(abandoned), pdas,
    instructions: { request_advance: instruction(sdk.buildRequestAdvance(config, trader, challenge)), release_account: instruction(sdk.buildReleaseAccount(config, trader, challenge)), close_account: instruction(sdk.buildCloseAccount(config, trader, challenge)) },
    plan: { instructions: plan.instructions.map(instruction), requiredSigners: plan.requiredSigners.map(key => key.toBase58()), computeUnitLimit: plan.computeUnitLimit } };
});
process.stdout.write(JSON.stringify(output));
