import { readFileSync } from "node:fs";
import { evaluate } from "./extended-support.mjs";
process.stdout.write(JSON.stringify(JSON.parse(readFileSync(0, "utf8")).map(evaluate)));
