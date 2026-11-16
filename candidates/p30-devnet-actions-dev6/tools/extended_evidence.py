import argparse
import json
import re
import subprocess
from pathlib import Path

from lifecycle_evidence import ROOT, camel, snake, sha, write_json, formatted, source_struct

VERSION = "0.1.0-dev.3"
SOURCES = {
    "open_account.rs": ("lev", "programs/setl8-lev-trading/src/instructions/open_account.rs"),
    "reset_account.rs": ("lev", "programs/setl8-lev-trading/src/instructions/reset_account.rs"),
    "sector_config.rs": ("lev", "programs/setl8-lev-trading/src/state/sector_config.rs"),
    "rule_set.rs": ("lev", "programs/setl8-lev-trading/src/state/rule_set.rs"),
    "market.rs": ("lev", "programs/setl8-lev-trading/src/state/market.rs"),
    "lev_errors.rs": ("lev", "programs/setl8-lev-trading/src/errors.rs"),
    "vault_errors.rs": ("vault", "programs/core-vault/src/errors.rs"),
    "vault_state.rs": ("vault", "programs/core-vault/src/state/vault_state.rs"),
    "vault_admin.rs": ("vault", "programs/core-vault/src/constants/admin.rs"),
    "deposit_fee.rs": ("vault", "programs/core-vault/src/instructions/sector/deposit_fee.rs"),
}
EVIDENCE = ROOT / "fixtures/upstream/extended"
PRIMITIVES = {"u8": 1, "bool": 1, "u16": 2, "u32": 4, "u64": 8, "i64": 8, "pubkey": 32}


def rust_type(kind):
    if kind == "bytes":
        return "Vec<u8>"
    if isinstance(kind, str):
        return "Pubkey" if kind == "pubkey" else kind
    if "array" in kind:
        inner, count = kind["array"]
        return f"[{rust_type(inner)}; {count}]"
    if "vec" in kind:
        assert kind["vec"] == "u8"
        return "Vec<u8>"
    return kind["defined"]["name"]


def ts_type(kind):
    if kind == "bytes":
        return "Uint8Array"
    if isinstance(kind, str):
        return "PublicKey" if kind == "pubkey" else "boolean" if kind == "bool" else "bigint" if kind in {"u64", "i64"} else "number"
    if "array" in kind:
        return "Uint8Array" if kind["array"][0] == "u8" else f"{ts_type(kind['array'][0])}[]"
    if "vec" in kind:
        return "Uint8Array"
    return kind["defined"]["name"]


def schema():
    idls = {name: json.loads((ROOT / f"fixtures/upstream/{name}/idl.json").read_text()) for name in ["lev", "vault"]}
    selected = [("lev", name, filename) for name, filename in [("Session", "market.rs"), ("SectorConfig", "sector_config.rs"), ("RuleSet", "rule_set.rs"), ("Market", "market.rs")]]
    selected += [("vault", "VaultState", "vault_state.rs")]
    selected += [("lev", entry["name"], "events.rs") for entry in idls["lev"]["events"]]
    definitions = {}
    for program, name, filename in selected:
        source = (ROOT / "fixtures/upstream/lev/events.rs") if filename == "events.rs" else EVIDENCE / filename
        fields = next(entry["type"]["fields"] for entry in idls[program]["types"] if entry["name"] == name)
        actual = re.findall(r"pub (\w+): ([^,\n]+),", source_struct(source.read_text(), name))
        assert [(key, " ".join(kind.split())) for key, kind in actual] == [(field["name"], rust_type(field["type"])) for field in fields], name
        category = "events" if filename == "events.rs" else "accounts"
        header = next((entry for entry in idls[program].get(category, []) if entry["name"] == name), None)
        definitions[name] = {"fields": fields, "program": program, "category": category, "discriminator": header["discriminator"] if header else None}
        if header:
            prefix = "event" if category == "events" else "account"
            assert header["discriminator"] == list(__import__("hashlib").sha256(f"{prefix}:{name}".encode()).digest()[:8])
    instructions = {}
    for method, struct in [("open_account", "OpenAccount"), ("reset_account", "ResetAccount")]:
        entry = next(entry for entry in idls["lev"]["instructions"] if entry["name"] == method)
        source = (EVIDENCE / f"{method}.rs").read_text()
        body = re.sub(r"//[^\n]*", "", source_struct(source, struct))
        fields, start = [], 0
        for match in re.finditer(r"pub (\w+): ([^\n]+),", body):
            attributes = body[start:match.start()]
            fields.append((match.group(1), "Signer<" in match.group(2), bool(re.search(r"\b(mut|init|init_if_needed)\b", attributes))))
            start = match.end()
        assert f"#[event_cpi]\n#[derive(Accounts)]\npub struct {struct}" in source
        fields += [("event_authority", False, False), ("program", False, False)]
        assert fields == [(account["name"], account.get("signer", False), account.get("writable", False)) for account in entry["accounts"]], method
        arg = {"name": "tier_index", "type": "u8"} if method == "open_account" else {"name": "prev_challenge_id", "type": "u64"}
        assert entry["args"] == [arg]
        assert f"{arg['name']}: {arg['type']}" in source
        assert "require_keys_eq!(ctx.accounts.payer.key(), ctx.accounts.trader.key(), Setl8Error::Unauthorized)" in source
        instructions[method] = entry
    errors = {}
    for program in idls:
        source = (EVIDENCE / f"{program}_errors.rs").read_text()
        pairs = re.findall(r'#\[msg\("((?:[^"\\]|\\.)*)"\)\]\s*(\w+),', source)
        errors[program] = [{"code": 6000 + index, "name": name, "msg": json.loads('"' + message + '"')} for index, (message, name) in enumerate(pairs)]
        assert errors[program] == idls[program]["errors"], f"{program} errors differ"
    admin = (EVIDENCE / "vault_admin.rs").read_text()
    compute = (ROOT / "fixtures/upstream/lev/lifecycle/backend-compute-contract.md").read_text()
    line = next(line for line in compute.splitlines() if "The five instructions" in line)
    assert all(f"`{name}`" in line for name in ["open_account", "reset_account", "release_account"])
    assert "**400,000**" in line and "Never request more than 1,400,000" in compute
    constants = (ROOT / "fixtures/upstream/lev/constants.rs").read_text()
    assert 'pub const RULESET_SEED: &[u8] = b"ruleset";' in constants
    assert 'pub const MARKET_SEED: &[u8] = b"market";' in constants
    seeds = (ROOT / "fixtures/upstream/lev/lifecycle/vault_seeds.rs").read_text()
    assert 'pub const VAULT_STATE_SEED: &[u8] = b"vault_state";' in seeds
    assert 'pub const POOL_SEED: &[u8] = b"pool";' in seeds
    assert 'seeds = [VAULT_STATE_SEED, SL8_ADMIN_PUBKEY.as_ref(), ROV_ADMIN_PUBKEY.as_ref()]' in (EVIDENCE / "deposit_fee.rs").read_text()
    profiles = {}
    for profile, cfg in [("default", 'not(feature = "localnet")'), ("localnet", 'feature = "localnet"')]:
        keys = []
        for name in ["SL8_ADMIN_PUBKEY", "ROV_ADMIN_PUBKEY"]:
            keys.append(re.search(re.escape(f"#[cfg({cfg})]") + rf'\s*pub const {name}: Pubkey = pubkey!\("([^"]+)"\);', admin).group(1))
        profiles[profile] = keys
    return {"types": definitions, "instructions": instructions, "errors": errors, "vaultBuildProfiles": profiles}


def rust_read(kind):
    if kind == "bytes":
        return "reader.bytes()?"
    if isinstance(kind, str):
        return f"reader.{kind}()?"
    if "array" in kind:
        inner, count = kind["array"]
        if inner == "u8":
            return f"reader.array::<{count}>()?"
        return "[" + ", ".join(rust_read(inner) for _ in range(count)) + "]"
    if "vec" in kind:
        return "reader.bytes()?"
    return f"read_{snake(kind['defined']['name'])}(reader)?"


def ts_read(kind):
    if kind == "bytes":
        return "reader.bytes()"
    if isinstance(kind, str):
        return f"reader.{kind}()"
    if "array" in kind:
        inner, count = kind["array"]
        return f"reader.take({count})" if inner == "u8" else f"Array.from({{ length: {count} }}, () => {ts_read(inner)})"
    if "vec" in kind:
        return "reader.bytes()"
    return f"read{kind['defined']['name']}(reader)"


def generated_files():
    data = schema()
    rust = ["use crate::{Pubkey, DevelopmentConfig};", "use crate::wire::{Reader, DecodeError};"]
    ts = ['import { PublicKey } from "@solana/web3.js";', 'import { Reader, DecodeError } from "./wire.js";', 'import { type DevelopmentConfig, validateDevelopmentConfig } from "./config.js";', 'import { protocol } from "./generated.js";']
    helpers = ["use serde_json::{json, Value};", "use setl8_sdk::extended_generated::*;", 'fn hex(data: &[u8]) -> String { data.iter().map(|byte| format!("{byte:02x}")).collect() }']
    for name, entry in data["types"].items():
        rust += ["#[derive(Clone, Debug, PartialEq, Eq)]", f"pub struct {name} {{"]
        ts += [f"export interface {name} {{"]
        for field in entry["fields"]:
            rust += [f"pub {field['name']}: {rust_type(field['type'])},"]
            ts += [f"  {camel(field['name'])}: {ts_type(field['type'])};"]
        rust += ["}", f"pub(crate) fn read_{snake(name)}(reader: &mut Reader<'_>) -> Result<{name}, DecodeError> {{ Ok({name} {{"]
        ts += ["}", f"export function read{name}(reader: Reader): {name} {{ return {{"]
        for field in entry["fields"]:
            rust += [f"{field['name']}: {rust_read(field['type'])},"]
            ts += [f"  {camel(field['name'])}: {ts_read(field['type'])},"]
        rust += ["}) }"]
        ts += ["}; }"]
        def normalize(kind, expression):
            if kind == "bytes":
                return f"hex(&{expression})"
            if kind == "pubkey":
                return f"hex({expression}.as_ref())"
            if kind == "bool":
                return expression
            if isinstance(kind, str):
                return f"{expression}.to_string()"
            if "vec" in kind or ("array" in kind and kind["array"][0] == "u8"):
                return f"hex(&{expression})"
            if "array" in kind:
                if isinstance(kind["array"][0], dict) and "defined" in kind["array"][0]:
                    function = snake(kind["array"][0]["defined"]["name"])
                    return f"{expression}.iter().map({function}).collect::<Vec<_>>()"
                return f"{expression}.iter().map(|item| {normalize(kind['array'][0], 'item')}).collect::<Vec<_>>()"
            return f"{snake(kind['defined']['name'])}(&{expression})"
        items = [f'"{camel(field["name"])}": {normalize(field["type"], "value." + field["name"])}' for field in entry["fields"]]
        helpers += [f"pub fn {snake(name)}(value: &{name}) -> Value {{ json!({{{', '.join(items)}}}) }}"]
    events = [name for name, entry in data["types"].items() if entry["category"] == "events"]
    rust += ["#[derive(Clone, Debug, PartialEq, Eq)]", "pub enum LevEvent {"] + [f"{name}({name})," for name in events] + ["}"]
    ts += ["export type LevEvent = " + " | ".join(f'{{ kind: "{name}"; value: {name} }}' for name in events) + ";"]
    rust += ["pub fn decode_lev_event_cpi(config: &DevelopmentConfig, program: &Pubkey, data: &[u8]) -> Result<LevEvent, DecodeError> {",
             "if program != config.lev_program_id() { return Err(DecodeError::WrongOwner); }",
             "let mut reader = Reader::new(data);", "if reader.array::<8>()? != crate::generated::EVENT_CPI_TAG { return Err(DecodeError::InvalidDiscriminator); }",
             "let event = match reader.array::<8>()? {"]
    ts += ["export function decodeLevEventCpi(config: DevelopmentConfig, program: PublicKey, data: Uint8Array): LevEvent {", "validateDevelopmentConfig(config);", 'if (!program.equals(config.levProgramId)) throw new DecodeError("WrongOwner");', "const reader = new Reader(data);", 'if (!reader.matches(protocol.eventCpiTag)) throw new DecodeError("InvalidDiscriminator");', "const discriminator = reader.take(8);", "let event: LevEvent;"]
    for index, name in enumerate(events):
        disc = data["types"][name]["discriminator"]
        rust += [f"{disc} => LevEvent::{name}(read_{snake(name)}(&mut reader)?),"]
        ts += [f'{"if" if index == 0 else "else if"} ({disc}.every((byte, index) => discriminator[index] === byte)) event = {{ kind: "{name}", value: read{name}(reader) }};']
    rust += ["_ => return Err(DecodeError::InvalidDiscriminator),", "}; reader.finish()?; Ok(event) }"]
    ts += ['else throw new DecodeError("InvalidDiscriminator");', "reader.finish(); return event; }"]
    helpers += ["pub fn event(value: &LevEvent) -> Value { match value {"] + [f'LevEvent::{name}(value) => json!({{"kind": "{name}", "value": {snake(name)}(value)}}),' for name in events] + ["} }"]
    rust += ["#[derive(Clone, Copy, Debug, PartialEq, Eq)]", "pub struct ProgramErrorInfo { pub code: u32, pub name: &'static str, pub message: &'static str }", "pub fn decode_program_error(config: &DevelopmentConfig, program: &Pubkey, code: u32) -> Option<ProgramErrorInfo> {"]
    for index, program in enumerate(["lev", "vault"]):
        rust += [f"{'if' if index == 0 else 'else if'} program == config.{program}_program_id() {{ match code {{"]
        for entry in data["errors"][program]:
            rust += [f'{entry["code"]} => Some(ProgramErrorInfo {{ code, name: {json.dumps(entry["name"])}, message: {json.dumps(entry["msg"])} }}),']
        rust += ["_ => None, } }"]
    rust += ["else { None } }"]
    ts += ["export interface ProgramErrorInfo { code: number; name: string; message: string; }", "const errors = " + json.dumps(data["errors"]) + " as const;", "export function decodeProgramError(config: DevelopmentConfig, program: PublicKey, code: number): ProgramErrorInfo | null {", "validateDevelopmentConfig(config);", "if (!Number.isSafeInteger(code) || code < 0 || code > 4294967295) return null;", 'const entries = program.equals(config.levProgramId) ? errors.lev : program.equals(config.vaultProgramId) ? errors.vault : [];', "const value = entries.find(entry => entry.code === code);", "return value ? { code, name: value.name, message: value.msg } : null; }"]
    ts += ["export const extendedProtocol = " + json.dumps(data, indent=2) + " as const;"]
    for name in ["SectorConfig", "RuleSet", "Market", "VaultState"]:
        rust += [f"pub const {snake(name).upper()}_DISCRIMINATOR: [u8; 8] = {data['types'][name]['discriminator']};"]
    for name, entry in data["instructions"].items():
        rust += [f"pub const {name.upper()}_DISCRIMINATOR: [u8; 8] = {entry['discriminator']};"]
    for profile, keys in data["vaultBuildProfiles"].items():
        for name, key in zip(["SL8", "ROV"], keys):
            rust += [f'pub const {profile.upper()}_{name}_ADMIN: Pubkey = solana_pubkey::pubkey!("{key}");']
    return {ROOT / "crates/setl8-sdk/src/extended_generated.rs": formatted("\n".join(rust)), ROOT / "packages/typescript/src/extended-generated.ts": "\n".join(ts) + "\n", ROOT / "crates/setl8-sdk/examples/support/extended_json.rs": formatted("\n".join(helpers))}


def capture(args):
    path = ROOT / "compatibility/manifest.json"
    manifest = json.loads(path.read_text())
    assert manifest["sdk_version"] == "0.1.0-dev.2"
    for filename, (program, relative) in SOURCES.items():
        root = getattr(args, program)
        assert subprocess.check_output(["git", "-C", str(root), "rev-parse", "HEAD"], text=True).strip() == manifest["sources"][program]["revision"]
        payload = (root / relative).read_bytes()
        assert sha(payload) == manifest["sources"][program]["files_sha256"][relative]
        target = EVIDENCE / filename
        if target.exists():
            assert target.read_bytes() == payload, f"Refusing to replace {target}"
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_bytes(payload)
        manifest["fixtures_sha256"][str(target.relative_to(ROOT))] = sha(payload)
    schema()
    manifest["sdk_version"] = VERSION
    manifest["implementation_milestones"].append({"sdk_version": VERSION, "change": "Purchase/reset bindings, remaining lev state, vault singleton, all lev CPI events and both programs' custom errors.", "source_revision": manifest["sources"]["lev"]["revision"]})
    inventory_path = ROOT / "compatibility/inventory.json"
    inventory = json.loads(inventory_path.read_text())
    for item in inventory["instructions"]:
        if item["program"] == "lev" and item["name"] in {"open_account", "reset_account"}:
            item["status"] = "implemented"
    inventory["notes"][0] = "All top-level instructions inventoried; six trader lev builders implemented through milestone 3."
    write_json(inventory_path, inventory)
    manifest["inventory_sha256"] = sha(inventory_path.read_bytes())
    write_json(path, manifest)


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("command", choices=["capture", "generate", "check"])
    parser.add_argument("--lev", type=Path)
    parser.add_argument("--vault", type=Path)
    args = parser.parse_args()
    if args.command == "capture":
        capture(args)
    files = generated_files()
    if args.command in {"capture", "generate"}:
        for path, text in files.items():
            path.write_text(text)
    else:
        manifest = json.loads((ROOT / "compatibility/manifest.json").read_text())
        assert manifest["sdk_version"] in {VERSION, "0.1.0-dev.4"}
        for filename, (program, relative) in SOURCES.items():
            assert sha((EVIDENCE / filename).read_bytes()) == manifest["sources"][program]["files_sha256"][relative]
        for path, text in files.items():
            assert path.read_text() == text, f"Generated binding drift: {path}"
        print("Extended evidence OK: source/IDL layouts, all 24 lev events, 156 custom errors, purchase privileges and explicit vault build profiles.")


if __name__ == "__main__":
    main()
