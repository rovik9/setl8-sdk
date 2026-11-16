import * as sdk from "../dist/index.js";
import { readFileSync } from "node:fs";

export const config = sdk.createDevelopmentConfig({ interfaceId: sdk.protocol.interfaceId, cluster: "localnet", genesisHash: new Uint8Array(32).fill(7), levProgramId: new sdk.PublicKey(sdk.protocol.levProgramId), vaultProgramId: new sdk.PublicKey(sdk.protocol.vaultProgramId) });
export const bytes = value => Buffer.from(value, "hex");
export const key = value => new sdk.PublicKey(bytes(value));
export function normalize(value) {
  if (value instanceof sdk.PublicKey) return Buffer.from(value.toBytes()).toString("hex");
  if (value instanceof Uint8Array) return Buffer.from(value).toString("hex");
  if (Array.isArray(value)) return value.map(normalize);
  if (value && typeof value === "object") return Object.fromEntries(Object.entries(value).map(([name, field]) => [name, normalize(field)]));
  return typeof value === "number" || typeof value === "bigint" ? String(value) : value;
}
export function inputAccounts(input) {
  return { ...input, trader: key(input.trader), mint: key(input.mint), traderTokenAccount: key(input.traderTokenAccount), vaultSl8TokenAccount: key(input.vaultSl8TokenAccount), feeTokenAccount: key(input.feeTokenAccount), nextChallengeId: BigInt(input.nextChallengeId) };
}
export function identity(fixture, name) {
  const pda = { SectorConfig: "config", RuleSet: "ruleset", Market: "market", VaultState: "vaultState" }[name];
  return { owner: name === "VaultState" ? config.vaultProgramId : config.levProgramId, address: pda ? new sdk.PublicKey(fixture.pdas[pda].address) : config.levProgramId };
}
export function decodeRecord(fixture, name, owner, address, data) {
  switch (name) {
    case "SectorConfig": return sdk.decodeSectorConfig(config, address, owner, data);
    case "RuleSet": return sdk.decodeRuleSet(config, address, owner, data);
    case "Market": return sdk.decodeMarket(config, address, owner, data);
    case "VaultState": return sdk.decodeVaultState(config, fixture.input.vaultBuildProfile, address, owner, data);
    default: {
      const event = sdk.decodeLevEventCpi(config, owner, data);
      if (event.kind !== name) throw new Error("Wrong event variant");
      return event.value;
    }
  }
}
const instruction = value => ({ program: value.programId.toBase58(), data: value.data.toString("hex"), accounts: value.keys.map(meta => [meta.pubkey.toBase58(), meta.isSigner, meta.isWritable]) });
export function evaluate(fixture) {
  const input = fixture.input;
  const accounts = inputAccounts(input);
  const records = Object.fromEntries(Object.entries(fixture.records).map(([name, record]) => {
    const { owner, address } = identity(fixture, name);
    return [name, normalize(decodeRecord(fixture, name, owner, address, bytes(record.data)))];
  }));
  const pdas = Object.fromEntries(Object.entries({ ruleset: sdk.deriveRuleSet(config, input.rulesetVersion), market: sdk.deriveMarket(config, input.marketId), vaultState: sdk.deriveVaultState(config, input.vaultBuildProfile), pool: sdk.deriveVaultPool(config, input.vaultBuildProfile, accounts.mint) }).map(([name, [address, bump]]) => [name, { address: address.toBase58(), bump }]));
  const vectors = JSON.parse(readFileSync(new URL("../../../crates/setl8-sdk/vendor/journal-types/tests/vectors.json", import.meta.url)));
  const journalAccounts = { evaluator: accounts.mint, trader: accounts.trader, challengeId: accounts.nextChallengeId, rulesetVersion: accounts.rulesetVersion };
  const planValue = plan => ({ instructions: plan.instructions.map(instruction), requiredSigners: plan.requiredSigners.map(key => key.toBase58()), computeUnitLimit: plan.computeUnitLimit });
  const journalPlans = ["Legacy", "V0Lookup"].flatMap(txFormat => [{ kind: "PostJournal" }, { kind: "ReportFail", reason: 0 }, { kind: "ReportFail", reason: 1 }].map(kind => {
    const plan = sdk.buildEvaluatorBatchPlan(config, journalAccounts, { ...kind, batchBytes: bytes(vectors.batch3.bytes), markets: [3], cuLimit: 270000n, txFormat });
    return { ...planValue(plan), format: plan.txFormat };
  }));
  const purchasePlans = [sdk.buildOpenAccountPlan(config, accounts, input.tierIndex), sdk.buildResetAccountPlan(config, accounts, BigInt(input.previousChallengeId))].map(planValue);
  return { records, pdas, journalPlans, purchasePlans, instructions: { open_account: instruction(sdk.buildOpenAccount(config, accounts, input.tierIndex)), reset_account: instruction(sdk.buildResetAccount(config, accounts, BigInt(input.previousChallengeId))) } };
}
