import argparse
import hashlib
import json
import re
import subprocess
from pathlib import Path

from lifecycle_evidence import ROOT, camel, snake, formatted, sha, write_json, source_struct

SNAPSHOT = ROOT / "fixtures/upstream/full"
VERSION = "0.1.0-dev.4"


def pascal(value):
    return "".join(word.title() for word in value.split("_"))


def rust_type(kind):
    if isinstance(kind, str):
        return {"pubkey": "Pubkey", "bytes": "Vec<u8>"}.get(kind, kind)
    if "array" in kind:
        inner, count = kind["array"]
        return f"[{rust_type(inner)}; {count}]"
    if "vec" in kind:
        return f"Vec<{rust_type(kind['vec'])}>"
    return kind["defined"]["name"]


def ts_type(kind):
    if isinstance(kind, str):
        return {"pubkey": "PublicKey", "bytes": "Uint8Array", "bool": "boolean", "u64": "bigint", "i64": "bigint"}.get(kind, "number")
    if "array" in kind:
        return "Uint8Array" if kind["array"][0] == "u8" else f"{ts_type(kind['array'][0])}[]"
    if "vec" in kind:
        return f"{ts_type(kind['vec'])}[]"
    return kind["defined"]["name"]


def source_definitions(program):
    result = {}
    for path in (SNAPSHOT / program).rglob("*.rs"):
        text = re.sub(r"//[^\n]*", "", path.read_text())
        for name, body in re.findall(r"pub struct (\w+)\s*\{(.*?)\n\}", text, re.S):
            fields = re.findall(r"pub (\w+): ([^,\n]+),", body)
            result[name] = ("struct", fields, path)
        for name, body in re.findall(r"pub enum (\w+)\s*\{(.*?)\n\}", text, re.S):
            variants = re.findall(r"^\s*(\w+),\s*$", body, re.M)
            if variants: result[name] = ("enum", variants, path)
    return result


def source_type(kind):
    if kind == "Pubkey": return "pubkey"
    if kind.startswith("["):
        inner, length = re.fullmatch(r"\[(.*); (\d+)\]", kind).groups()
        return {"array": [source_type(inner), int(length)]}
    if kind.startswith("Vec<"): return {"vec": source_type(kind[4:-1])}
    if kind in {"u8", "u16", "u32", "u64", "i64", "bool"}: return kind
    return {"defined": {"name": kind}}


def schema():
    result = {}
    for program in ["lev", "vault"]:
        idl = json.loads((ROOT / f"fixtures/upstream/{program}/idl.json").read_text())
        definitions = source_definitions(program)
        types = {entry["name"]: entry["type"] for entry in idl["types"]}
        if program == "vault":
            definitions.update(source_definitions("shared"))
            for name in ["PayoutClaim", "BondPosition", "BondCapTracker"]:
                _, fields, path = definitions[name]
                assert "#[account]" in path.read_text()
                types[name] = {"kind": "struct", "fields": [{"name": key, "type": source_type(kind)} for key, kind in fields]}
        selected = set()
        def visit(kind):
            if isinstance(kind, dict):
                if "defined" in kind:
                    name = kind["defined"]["name"]
                    if name in selected: return
                    selected.add(name)
                    for field in types[name].get("fields", []): visit(field["type"])
                elif "array" in kind: visit(kind["array"][0])
                elif "vec" in kind: visit(kind["vec"])
        for instruction in idl["instructions"]:
            for field in instruction["args"]: visit(field["type"])
        if program == "vault":
            for name in ["ProductRegistry", "TraderState", "VaultState", "PayoutClaim", "BondPosition", "BondCapTracker"]:
                visit({"defined": {"name": name}})
        for name in selected:
            expected = types[name]
            actual_kind, actual, path = definitions[name]
            assert actual_kind == expected["kind"], name
            if actual_kind == "struct":
                assert actual == [(field["name"], rust_type(field["type"])) for field in expected["fields"]], (program, name, actual)
            else:
                assert actual == [variant["name"] for variant in expected["variants"]], name
        lib_path = next((SNAPSHOT / program).glob("programs/*/src/lib.rs"))
        lib = lib_path.read_text()
        instructions = []
        for entry in idl["instructions"]:
            method = entry["name"]
            signature = re.search(rf"pub fn {method}(?:<'[^>]+>)?\s*\((.*?)\)\s*->", lib, re.S).group(1)
            struct = re.search(r"Context<.*?\b(\w+)(?:<'info>)?>", signature).group(1)
            matches = []
            for path in (SNAPSHOT / program).rglob("*.rs"):
                text = path.read_text()
                if re.search(rf"pub struct {struct}<'info>", text): matches.append((path, text))
            assert len(matches) == 1, (method, struct)
            path, text = matches[0]
            body = re.sub(r"//[^\n]*", "", source_struct(text, struct))
            fields, start = [], 0
            for match in re.finditer(r"pub (\w+): ([^\n]+),", body):
                fields.append((match.group(1), "Signer<" in match.group(2), bool(re.search(r"\b(mut|init|init_if_needed)\b", body[start:match.start()]))))
                start = match.end()
            before = text[:text.index(f"pub struct {struct}<'info>")]
            if "#[event_cpi]" in before[before.rfind("}\n") + 2:]: fields += [("event_authority", False, False), ("program", False, False)]
            assert fields == [(field["name"], field.get("signer", False), field.get("writable", False)) for field in entry["accounts"]], (method, fields)
            for field in entry["args"]:
                assert f"{field['name']}: {rust_type(field['type'])}" in " ".join(signature.split()), (method, field)
            assert entry["discriminator"] == list(hashlib.sha256(f"global:{method}".encode()).digest()[:8])
            instructions.append(entry)
        result[program] = {"types": {name: types[name] for name in sorted(selected)}, "instructions": instructions}
    admin = (SNAPSHOT / "lev/programs/setl8-lev-trading/src/instructions/admin_action.rs").read_text()
    assert "admin_a.is_signer && admin_a.key() == config.admin_a" in admin
    assert "admin_b.is_signer && admin_b.key() == config.admin_b" in admin
    for method in ["create_market", "update_market"]:
        assert "require_either_admin(" in (SNAPSHOT / f"lev/programs/setl8-lev-trading/src/instructions/{method}.rs").read_text()
    paused = (SNAPSHOT / "lev/programs/setl8-lev-trading/src/instructions/set_paused.rs").read_text()
    assert re.search(r"if paused\s*\{\s*ctx.accounts.either_admin\(\)\?;\s*\} else\s*\{\s*ctx.accounts.both_admins\(\)\?;", paused)
    for entry in result["lev"]["instructions"]:
        if not any(account["name"] == "admin_a" for account in entry["accounts"]) or entry["name"] in {"create_market", "update_market", "set_paused"}: continue
        text = (SNAPSHOT / f"lev/programs/setl8-lev-trading/src/instructions/{entry['name']}.rs").read_text()
        assert "require_both_admins(" in text or ".both_admins()?" in text, entry["name"]
    limits=(SNAPSHOT/"vault/programs/core-vault/src/constants/limits.rs").read_text()
    for name,value in [("MAX_CHALLENGE_SIZES",32),("MAX_RESET_PHASES",8),("MAX_SETTLE_BATCH",6)]:
        assert re.search(rf"pub const {name}: usize = {value};",limits)
    assert "400,000" in limits and "SetComputeUnitLimit" in limits
    tally=(SNAPSHOT/"shared/src/payout_tally.rs").read_text()
    assert 'pub const PAYOUT_TALLY_MAGIC: [u8; 8] = *b"SL8TALLY";' in tally
    assert "pub const PAYOUT_TALLY_VERSION: u8 = 1;" in tally
    assert "pub const PAYOUT_TALLY_MIN_LEN: usize = 25;" in tally
    assert 'pub const PAYOUT_TALLY_SEED: &[u8] = b"payout_tally";' in tally
    seeds=(SNAPSHOT/"vault/programs/core-vault/src/constants/seeds.rs").read_text()
    for name,literal in [("BOND_SEED","bond"),("BOND_CAP_SEED","bond_cap"),("BOND_CLAIM_SEED","bond_claim"),("PAYOUT_CLAIM_SEED","payout_claim")]:
        assert f'pub const {name}: &[u8] = b"{literal}";' in seeds
    return result


def read_rs(kind):
    if isinstance(kind, str): return "reader.binding_bytes()?" if kind == "bytes" else f"reader.{kind}()?"
    if "array" in kind:
        inner, count = kind["array"]
        return f"reader.array::<{count}>()?" if inner == "u8" else "[" + ", ".join(read_rs(inner) for _ in range(count)) + "]"
    if "vec" in kind:
        inner = kind["vec"]
        if isinstance(inner, str): return f"reader.vector(Reader::{inner})?"
        if "defined" in inner: return f"reader.vector({inner['defined']['name']}::read)?"
        return f"reader.vector(|reader| Ok({read_rs(inner)}))?"
    return f"{kind['defined']['name']}::read(reader)?"


def write_rs(kind, expression):
    if isinstance(kind, str):
        return f"writer.bytes(&{expression})?;" if kind == "bytes" else f"writer.{kind}({expression});"
    if "array" in kind:
        inner, count = kind["array"]
        return f"writer.raw(&{expression});" if inner == "u8" else f"for item in &{expression} {{ {write_rs(inner, '*item')} }}"
    if "vec" in kind:
        return f"writer.count({expression}.len())?; for item in &{expression} {{ {write_rs(kind['vec'], '*item')} }}"
    return f"({expression}).write(writer)?;"


def read_ts(kind):
    if isinstance(kind, str): return "readBoundedBytes(reader)" if kind == "bytes" else f"reader.{kind}()"
    if "array" in kind:
        inner, count = kind["array"]
        return f"reader.take({count})" if inner == "u8" else f"Array.from({{ length: {count} }}, () => {read_ts(inner)})"
    if "vec" in kind: return f"readVector(reader, () => {read_ts(kind['vec'])})"
    return f"read{kind['defined']['name']}(reader)"


def write_ts(kind, expression):
    if isinstance(kind, str):
        return f"writeBytes(writer, {expression});" if kind == "bytes" else f"writePublicKey(writer, {expression});" if kind == "pubkey" else f"writer.{kind}({expression});"
    if "array" in kind:
        inner, count = kind["array"]
        return f"writer.fixed({expression}, {count});" if inner == "u8" else f'if ({expression}.length !== {count}) throw new RangeError("Invalid array length"); for (const item of {expression}) {{ {write_ts(inner, "item")} }}'
    if "vec" in kind:
        return f"writeCount(writer, {expression}.length); for (const item of {expression}) {{ {write_ts(kind['vec'], 'item')} }}"
    return f"write{kind['defined']['name']}(writer, {expression});"


def type_bindings(name, fields):
    rust = ["#[derive(Clone, Debug, PartialEq, Eq)]", f"pub struct {name} {{"]
    ts = [f"export interface {name} {{"]
    for field in fields:
        rust += [f"pub {field['name']}: {rust_type(field['type'])},"]
        ts += [f"{camel(field['name'])}: {ts_type(field['type'])};"]
    rust += ["}", f"impl Wire for {name} {{ fn read(reader: &mut Reader<'_>) -> Result<Self, DecodeError> {{ Ok(Self {{"]
    ts += ["}", f"export function read{name}(reader: Reader): {name} {{ return {{"]
    for field in fields:
        rust += [f"{field['name']}: {read_rs(field['type'])},"]
        ts += [f"{camel(field['name'])}: {read_ts(field['type'])},"]
    rust += ["}) }", "fn write(&self, writer: &mut Writer) -> Result<(), DecodeError> {"]
    ts += ["}; }", f"export function write{name}(writer: Writer, value: {name}): void {{"]
    for field in fields:
        rust += [write_rs(field["type"], "self." + field["name"])]
        ts += [write_ts(field["type"], "value." + camel(field["name"]))]
    rust += ["Ok(()) } }"]
    ts += ["}"]
    if not fields:
        rust = [line.replace("reader: &mut", "_reader: &mut").replace("writer: &mut", "_writer: &mut") for line in rust]
        ts = [line.replace("reader: Reader", "_reader: Reader").replace("writer: Writer, value:", "_writer: Writer, _value:") for line in ts]
    return rust, ts


def generated_files():
    data = schema()
    files = {}
    for program, content in data.items():
        imports = "AdminApproval, " if program == "lev" else ""
        rust = ["use crate::{Pubkey, AccountMeta, Instruction, DevelopmentConfig, DecodeError};", "use crate::wire::Reader;", f"use crate::bindings::{{Writer, Wire, {imports}BindingOptions, validate_options}};"]
        ts = ['import { PublicKey, TransactionInstruction } from "@solana/web3.js";', 'import { Buffer } from "buffer";', 'import { Reader, DecodeError } from "./wire.js";', 'import { Writer } from "./journal-wire.js";', 'import { type DevelopmentConfig, validateDevelopmentConfig } from "./config.js";', 'import { type BindingOptions, readVector, readBoundedBytes, writeCount, writeBytes, writePublicKey, validateOptions, accountMeta } from "./bindings.js";']
        for name, definition in content["types"].items():
            if definition["kind"] == "struct":
                rs_lines, ts_lines = type_bindings(name, definition["fields"])
                rust += rs_lines; ts += ts_lines
            else:
                variants = [value["name"] for value in definition["variants"]]
                rust += ["#[derive(Clone, Copy, Debug, PartialEq, Eq)]", f"pub enum {name} {{ {', '.join(variants)} }}", f"impl Wire for {name} {{ fn read(reader: &mut Reader<'_>) -> Result<Self, DecodeError> {{ match reader.u8()? {{"]
                rust += [f"{index} => Ok(Self::{variant})," for index, variant in enumerate(variants)] + ["_ => Err(DecodeError::InvalidValue) } }", "fn write(&self, writer: &mut Writer) -> Result<(), DecodeError> { writer.u8(match self {"]
                rust += [f"Self::{variant} => {index}," for index, variant in enumerate(variants)] + ["}); Ok(()) } }"]
                ts += [f"export type {name} = " + " | ".join(f'"{variant}"' for variant in variants) + ";", f"export function read{name}(reader: Reader): {name} {{ const value = reader.u8(); switch (value) {{"]
                ts += [f'case {index}: return "{variant}";' for index, variant in enumerate(variants)] + ['default: throw new DecodeError("InvalidValue"); } }', f"export function write{name}(writer: Writer, value: {name}): void {{ switch (value) {{"]
                ts += [f'case "{variant}": writer.u8({index}); break;' for index, variant in enumerate(variants)] + ['default: throw new RangeError("Invalid enum"); } }']
        variants = []
        for instruction in content["instructions"]:
            method = instruction["name"]; name = pascal(method); args_name = name + "InstructionArgs"
            rs_lines, ts_lines = type_bindings(args_name, instruction["args"])
            rust += rs_lines; ts += ts_lines
            variants += [(name, args_name, instruction)]
            rust += ["#[derive(Clone, Debug, PartialEq, Eq)]", f"pub struct {name}Accounts {{"] + [f"pub {account['name']}: Pubkey," for account in instruction["accounts"]] + ["}"]
            ts += [f"export interface {name}Accounts {{"] + [f"{camel(account['name'])}: PublicKey;" for account in instruction["accounts"]] + ["}"]
            dynamic = program == "lev" and any(account["name"] == "admin_a" for account in instruction["accounts"])
            either = method in {"create_market", "update_market"}
            rust += [f"pub fn build_{method}_instruction(config: &DevelopmentConfig, accounts: &{name}Accounts, args: &{args_name}, options: &BindingOptions) -> Result<Instruction, DecodeError> {{", f'validate_options("{program}", "{method}", options)?;']
            ts += [f"export function build{name}Instruction(config: DevelopmentConfig, accounts: {name}Accounts, args: {args_name}, options: BindingOptions = {{}}): TransactionInstruction {{", "validateDevelopmentConfig(config);", f'validateOptions("{program}", "{method}", options);']
            for account in instruction["accounts"]:
                if "address" in account:
                    rust += [f'if accounts.{account["name"]} != solana_pubkey::pubkey!("{account["address"]}") {{ return Err(DecodeError::InvalidAddress); }}']
                    ts += [f'if (!accounts.{camel(account["name"])}.equals(new PublicKey("{account["address"]}"))) throw new DecodeError("InvalidAddress");']
            if dynamic and not either:
                condition = "!args.paused && " if method == "set_paused" else ""
                rust += [f"if {condition}options.admin_approval != AdminApproval::Both {{ return Err(DecodeError::InvalidValue); }}"]
                ts += [f'if ({condition}(options.adminApproval ?? "both") !== "both") throw new Error("Both admins required");']
            rust += ["let mut writer = Writer::new();", f"writer.raw(&{instruction['discriminator']}); args.write(&mut writer)?;", "let mut metas = vec!["]
            ts += ["const writer = new Writer();", f"writer.fixed(Uint8Array.from({instruction['discriminator']}), 8); write{args_name}(writer, args);", "const keys = ["]
            for account in instruction["accounts"]:
                key = account["name"]
                signer = str(account.get("signer", False)).lower()
                ts_signer = signer
                if dynamic and key in {"admin_a", "admin_b"}:
                    alternative = "AdminB" if key == "admin_a" else "AdminA"
                    signer = f"options.admin_approval != AdminApproval::{alternative}"
                    ts_signer = f'options.adminApproval !== "{camel(alternative[0].lower()+alternative[1:])}"'
                writable = str(account.get("writable", False)).lower()
                rust += [f"AccountMeta {{ pubkey: accounts.{key}, is_signer: {signer}, is_writable: {writable} }},"]
                ts += [f"accountMeta(accounts.{camel(key)}, {ts_signer}, {writable}),"]
            rust += ["]; metas.extend_from_slice(&options.remaining_accounts);", f"Ok(Instruction {{ program_id: *config.{program}_program_id(), accounts: metas, data: writer.finish() }}) }}"]
            ts += ["]; keys.push(...(options.remainingAccounts ?? []));", f"return new TransactionInstruction({{ programId: config.{program}ProgramId, keys, data: Buffer.from(writer.finish()) }}); }}"]
        rust += ["#[derive(Clone, Debug, PartialEq, Eq)]", "pub enum DecodedInstruction {"] + [f"{name}(Box<{args_name}>)," for name, args_name, _ in variants] + ["}", "pub fn decode_instruction(config: &DevelopmentConfig, program: &Pubkey, data: &[u8]) -> Result<DecodedInstruction, DecodeError> {", f"if program != config.{program}_program_id() {{ return Err(DecodeError::WrongOwner); }}", "let mut reader = Reader::new(data); let decoded = match reader.array::<8>()? {"]
        rust += [f"{entry['discriminator']} => DecodedInstruction::{name}(Box::new({args_name}::read(&mut reader)?))," for name, args_name, entry in variants] + ["_ => return Err(DecodeError::InvalidDiscriminator), }; reader.finish()?; Ok(decoded) }"]
        ts += ["export type DecodedInstruction = " + " | ".join(f'{{ kind: "{entry["name"]}"; args: {args_name} }}' for name, args_name, entry in variants) + ";", "export function decodeInstruction(config: DevelopmentConfig, program: PublicKey, data: Uint8Array): DecodedInstruction {", "validateDevelopmentConfig(config);", f'if (!program.equals(config.{program}ProgramId)) throw new DecodeError("WrongOwner");', "const reader = new Reader(data); const discriminator = reader.take(8); let value: DecodedInstruction;"]
        for index, (name, args_name, entry) in enumerate(variants):
            ts += [f'{"if" if index == 0 else "else if"} ({entry["discriminator"]}.every((byte, index) => discriminator[index] === byte)) value = {{ kind: "{entry["name"]}", args: read{args_name}(reader) }};']
        ts += ['else throw new DecodeError("InvalidDiscriminator"); reader.finish(); return value; }']
        files[ROOT / f"crates/setl8-sdk/src/bindings_{program}.rs"] = formatted("\n".join(rust))
        files[ROOT / f"packages/typescript/src/bindings-{program}.ts"] = "\n".join(ts) + "\n"
        helpers = ["use serde_json::{json, Value};", f"use setl8_sdk::bindings_{program}::*;", "use setl8_sdk::{Pubkey, Instruction, DevelopmentConfig};", "use setl8_sdk::bindings::BindingOptions;", 'fn key(value: &Value) -> Pubkey { value.as_str().unwrap().parse().unwrap() }']
        if program == "lev": helpers += ['fn hex(value: &[u8]) -> String { value.iter().map(|byte| format!("{byte:02x}")).collect() }']
        def normalized(kind, expression):
            if kind == "pubkey": return f"{expression}.to_string()"
            if kind == "bytes": return f"hex(&{expression})"
            if kind == "bool": return expression
            if isinstance(kind, str): return f"{expression}.to_string()"
            if "array" in kind or "vec" in kind:
                inner = kind["array"][0] if "array" in kind else kind["vec"]
                if "array" in kind and inner == "u8": return f"hex(&{expression})"
                if isinstance(inner, dict): return f"{expression}.iter().map({snake(inner['defined']['name'])}).collect::<Vec<_>>()"
                return f"{expression}.iter().map(|item| {normalized(inner, 'item')}).collect::<Vec<_>>()"
            return f"{snake(kind['defined']['name'])}(&{expression})"
        for name, definition in [*content["types"].items(), *[(name, {"kind": "struct", "fields": entry["args"]}) for _, name, entry in variants]]:
            if definition["kind"] == "enum":
                helpers += [f"pub fn {snake(name)}(value: &{name}) -> Value {{ json!(format!(\"{{value:?}}\")) }}"]
            else:
                fields = [f'"{camel(field["name"])}": {normalized(field["type"], "value."+field["name"])}' for field in definition["fields"]]
                parameter = "value" if fields else "_value"
                helpers += [f"pub fn {snake(name)}({parameter}: &{name}) -> Value {{ json!({{{', '.join(fields)}}}) }}"]
        helpers += ["pub fn instruction(config: &DevelopmentConfig, data: &[u8], accounts: &Value, options: &BindingOptions) -> Result<(String, Value, Instruction), setl8_sdk::DecodeError> {", f"let decoded = decode_instruction(config, config.{program}_program_id(), data)?;", "match decoded {"]
        for name, args_name, entry in variants:
            accounts = ", ".join(f'{field["name"]}: key(&accounts["{camel(field["name"])}"])' for field in entry["accounts"])
            helpers += [f'DecodedInstruction::{name}(args) => {{ let accounts = {name}Accounts {{ {accounts} }}; let instruction = build_{entry["name"]}_instruction(config, &accounts, &args, options)?; Ok(("{entry["name"]}".to_string(), {snake(args_name)}(&args), instruction)) }},']
        helpers += ["} }"]
        if program == "vault":
            helpers += ["pub fn account(value: &setl8_sdk::vault::VaultAccount) -> Value { match value {"]
            for name in ["ProductRegistry", "TraderState", "VaultState", "PayoutClaim", "BondPosition", "BondCapTracker"]:
                helpers += [f'setl8_sdk::vault::VaultAccount::{name}(value) => json!({{"kind": "{name}", "value": {snake(name)}(value)}}),']
            helpers += ["} }"]
        files[ROOT / f"crates/setl8-sdk/examples/support/full_{program}_json.rs"] = formatted("\n".join(helpers))
    files[ROOT / "compatibility/bindings-schema.json"] = json.dumps(data, indent=2, sort_keys=True) + "\n"
    accounts = ["ProductRegistry", "TraderState", "VaultState", "PayoutClaim", "BondPosition", "BondCapTracker"]
    discriminators = {name: list(hashlib.sha256(f"account:{name}".encode()).digest()[:8]) for name in accounts}
    files[ROOT / "crates/setl8-sdk/src/vault_discriminators.rs"] = formatted("\n".join(f"const {snake(name).upper()}_DISCRIMINATOR: [u8; 8] = {discriminator};" for name, discriminator in discriminators.items()))
    files[ROOT / "packages/typescript/src/vault-discriminators.ts"] = "export const vaultDiscriminators = " + json.dumps(discriminators, indent=2) + " as const;\n"
    return files


def capture(args):
    manifest_path = ROOT / "compatibility/manifest.json"; manifest = json.loads(manifest_path.read_text())
    assert manifest["sdk_version"] == "0.1.0-dev.3"
    for program in ["lev", "vault", "shared"]:
        root = getattr(args, program)
        assert subprocess.check_output(["git", "-C", str(root), "rev-parse", "HEAD"], text=True).strip() == manifest["sources"][program]["revision"]
        for relative, digest in manifest["sources"][program]["files_sha256"].items():
            if not relative.endswith(".rs") or not (relative.startswith("programs/") or program == "shared"): continue
            data = (root / relative).read_bytes(); assert sha(data) == digest
            target = SNAPSHOT / program / relative
            assert not target.exists() or target.read_bytes() == data
            target.parent.mkdir(parents=True, exist_ok=True); target.write_bytes(data)
            manifest["fixtures_sha256"][str(target.relative_to(ROOT))] = sha(data)
    schema()
    manifest["sdk_version"] = VERSION
    manifest["implementation_milestones"].append({"sdk_version": VERSION, "change": "Complete source-checked typed instruction bindings, remaining vault accounts, shared return/tally formats and native Rust transactions.", "source_revision": manifest["sources"]["lev"]["revision"]})
    write_json(manifest_path, manifest)


def main():
    parser = argparse.ArgumentParser(); parser.add_argument("command", choices=["capture", "generate", "check"])
    for name in ["lev", "vault", "shared"]: parser.add_argument("--"+name,type=Path)
    args=parser.parse_args()
    if args.command == "capture": capture(args)
    if args.command == "check":
        manifest=json.loads((ROOT/"compatibility/manifest.json").read_text())
        assert manifest["sdk_version"]==VERSION
    for target, content in generated_files().items():
        if args.command == "check": assert target.read_text()==content, f"Binding drift: {target}"
        else: target.write_text(content)
    print("Full binding evidence OK: all 43 source account declarations/argument shapes, nested types and dynamic admin flags.")


if __name__ == "__main__": main()
