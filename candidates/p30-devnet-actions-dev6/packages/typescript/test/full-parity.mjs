import {readFileSync} from "node:fs";
import {instructionCase,accountCase} from "./full-support.mjs";
const document=JSON.parse(readFileSync(0,"utf8"));
const schema=JSON.parse(readFileSync(new URL("../../../compatibility/bindings-schema.json",import.meta.url)));
process.stdout.write(JSON.stringify({instructions:document.instructions.map(fixture=>instructionCase(fixture,schema)),accounts:document.accounts.map(accountCase)}));
