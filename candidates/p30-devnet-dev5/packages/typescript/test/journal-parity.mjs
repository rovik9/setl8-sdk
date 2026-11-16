import { readFileSync } from "node:fs";
import * as sdk from "../dist/index.js";
import { normalize } from "./extended-support.mjs";

const hex = value => Buffer.from(value).toString("hex");
const bytes = value => Buffer.from(value, "hex");
const result = [];
for (const fixture of JSON.parse(readFileSync(0, "utf8"))) {
  try {
    const data = bytes(fixture.bytes);
    let value, encoded, hash = null;
    if (fixture.kind === "event") {
      value = sdk.decodeJournalEvent(data); encoded = sdk.encodeJournalEvent(value);
      if (fixture.hash) hash = hex(await sdk.journalNextHash(bytes(fixture.previous), BigInt(fixture.seq), value, fixture.proof ? sdk.decodePriceProof(bytes(fixture.proof)) : undefined));
    } else if (fixture.kind === "proof") {
      value = sdk.decodePriceProof(data); encoded = sdk.encodePriceProof(value);
      if (fixture.hash) hash = hex(await sdk.journalProofDigest(value));
    } else {
      value = sdk.decodeJournalBatch(data); encoded = sdk.encodeJournalBatch(value);
    }
    result.push({ value: normalize(value), bytes: hex(encoded), hash });
  } catch { result.push(null); }
}
process.stdout.write(JSON.stringify(result));
