import argparse
import hashlib
import json
import re
import subprocess
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
VERSION = "0.1.0-dev.2"
SOURCES = {
    "request_advance.rs": ("lev", "programs/setl8-lev-trading/src/instructions/request_advance.rs"),
    "activity.rs": ("lev", "programs/setl8-lev-trading/src/instructions/activity.rs"),
    "close_account.rs": ("lev", "programs/setl8-lev-trading/src/instructions/close_account.rs"),
    "trading_account.rs": ("lev", "programs/setl8-lev-trading/src/state/trading_account.rs"),
    "vault_seeds.rs": ("vault", "programs/core-vault/src/constants/seeds.rs"),
    "record_activity.rs": ("vault", "programs/core-vault/src/instructions/sector/record_activity.rs"),
    "backend-compute-contract.md": ("lev", "handover/backend-compute-contract.md"),
}
TYPE_SOURCES = {
    "TradingAccount": "lifecycle/trading_account.rs",
    "WalletProfile": "wallet_profile.rs",
    "PassRequested": "events.rs",
    "AccountAbandoned": "events.rs",
}
WIDTHS = {"pubkey": 32, "u64": 8, "i64": 8, "u32": 4, "u16": 2, "u8": 1}


def sha(data):
    return hashlib.sha256(data).hexdigest()


def write_json(path, value):
    path.write_text(json.dumps(value, indent=2, sort_keys=True) + "\n")


def camel(name):
    first, *tail = name.split("_")
    return first + "".join(part.title() for part in tail)


def snake(name):
    return re.sub(r"(?<!^)(?=[A-Z])", "_", name).lower()


def rust_type(kind):
    if kind == "pubkey":
        return "Pubkey"
    if isinstance(kind, dict):
        primitive, length = kind["array"]
        return f"[{primitive}; {length}]"
    return kind


def source_struct(text, name):
    match = re.search(rf"pub struct {name}(?:<'info>)?\s*\{{([\s\S]*?)\n\}}", text)
    assert match, f"Missing source struct {name}"
    return match.group(1)


def schema():
    idl = json.loads((ROOT / "fixtures/upstream/lev/idl.json").read_text())
    types = {}
    for name, source in TYPE_SOURCES.items():
        definition = next(value for value in idl["types"] if value["name"] == name)
        text = (ROOT / "fixtures/upstream/lev" / source).read_text()
        actual = [(key, " ".join(kind.split())) for key, kind in re.findall(r"pub (\w+): ([^,\n]+),", source_struct(text, name))]
        expected = [(field["name"], rust_type(field["type"])) for field in definition["type"]["fields"]]
        assert actual == expected, f"Source/IDL layout drift: {name}"
        category = "accounts" if name in {"TradingAccount", "WalletProfile"} else "events"
        discriminator = next(value["discriminator"] for value in idl[category] if value["name"] == name)
        offset = 8 if category == "accounts" else 16
        fields = []
        for field in definition["type"]["fields"]:
            kind = field["type"]
            width = WIDTHS[kind] if isinstance(kind, str) else kind["array"][1]
            fields.append({"name": field["name"], "tsName": camel(field["name"]), "type": kind, "offset": offset, "width": width})
            offset += width
        types[name] = {"discriminator": discriminator, "length": offset, "fields": fields}
    assert types["TradingAccount"]["length"] == 207
    assert types["WalletProfile"]["length"] == 56
    table = re.findall(r'\("(\w+)", (\d+), (\d+)\)', (ROOT / "fixtures/upstream/lev/lifecycle/trading_account.rs").read_text())
    assert [(field["name"], str(field["offset"]), str(field["width"])) for field in types["TradingAccount"]["fields"]] == table[:28], "Source's independent offset table differs"
    instructions = {}
    for method, struct, filename in [("request_advance", "RequestAdvance", "request_advance.rs"), ("release_account", "ReleaseAccount", "activity.rs"), ("close_account", "CloseAccount", "close_account.rs")]:
        value = next(item for item in idl["instructions"] if item["name"] == method)
        text = (ROOT / "fixtures/upstream/lev/lifecycle" / filename).read_text()
        body = source_struct(text, struct)
        fields = []
        start = 0
        for match in re.finditer(r"pub (\w+): ([^\n]+),", body):
            attributes = body[start:match.start()]
            fields.append((match.group(1), "Signer<" in match.group(2), bool(re.search(r"#\[account\([\s\S]*?\bmut\b", attributes))))
            start = match.end()
        event_cpi = bool(re.search(rf"#\[event_cpi\]\s*#\[derive\(Accounts\)\]\s*pub struct {struct}\b", text))
        if event_cpi:
            fields.extend([("event_authority", False, False), ("program", False, False)])
        assert fields == [(item["name"], item.get("signer", False), item.get("writable", False)) for item in value["accounts"]], f"Source/IDL account flags differ: {method}"
        assert value["args"] == []
        assert value["discriminator"] == list(hashlib.sha256(f"global:{method}".encode()).digest()[:8])
        instructions[method] = value
    constants = (ROOT / "fixtures/upstream/lev/constants.rs").read_text()
    for key, value in [("CONFIG_SEED", "config"), ("WALLET_SEED", "wallet"), ("SECTOR_AUTHORITY_SEED", "setl8_sector_authority")]:
        assert f'pub const {key}: &[u8] = b"{value}";' in constants
    vault = (ROOT / "fixtures/upstream/lev/lifecycle/vault_seeds.rs").read_text()
    assert 'pub const PRODUCT_REGISTRY_SEED: &[u8] = b"product_registry";' in vault
    assert 'pub const TRADER_STATE_SEED: &[u8] = b"trader_state";' in vault
    activity = (ROOT / "fixtures/upstream/lev/lifecycle/record_activity.rs").read_text()
    assert re.search(r"TRADER_STATE_SEED,\s*product_program_id.as_ref\(\),\s*trader_wallet.as_ref\(\),\s*&challenge_id.to_le_bytes\(\)", activity)
    assert 'seeds = [PRODUCT_REGISTRY_SEED, product_program_id.as_ref()]' in activity
    document = (ROOT / "fixtures/upstream/lev/lifecycle/backend-compute-contract.md").read_text()
    line = next(line for line in document.splitlines() if "The five instructions" in line)
    assert "`release_account`" in line
    limit = int(re.search(r"\*\*([\d,]+)\*\*", line).group(1).replace(",", ""))
    assert limit == 400000
    assert re.search(r"pub const PASS_VIOLATION: u8 = 3;", constants)
    return {"types": types, "instructions": instructions, "releaseAccountCuLimit": limit}


def formatted(text):
    return subprocess.check_output(["rustfmt", "--emit", "stdout", "--edition", "2021"], input=text, text=True, cwd=ROOT)


def generated_files():
    value = schema()
    rust = ["use crate::Pubkey;", "use crate::accounts::{read_array, AccountDecodeError};"]
    ts = ['import { PublicKey } from "@solana/web3.js";', "export const lifecycleProtocol = " + json.dumps(value, indent=2) + " as const;"]
    json_helpers = ["use serde_json::{json, Value};", "use setl8_sdk::*;", "fn hex(data: &[u8]) -> String { data.iter().map(|byte| format!(\"{byte:02x}\")).collect() }"]
    for name, definition in value["types"].items():
        rust.append(f'pub const {snake(name).upper()}_DISCRIMINATOR: [u8; 8] = {definition["discriminator"]};')
        rust.append(f'pub const {snake(name).upper()}_LEN: usize = {definition["length"]};')
        rust.extend(["#[derive(Clone, Copy, Debug, PartialEq, Eq)]", f"pub struct {name} {{"])
        ts.append(f"export interface {name} {{")
        json_fields = []
        for field in definition["fields"]:
            key, kind, ts_key = field["name"], field["type"], field["tsName"]
            rust.append(f"pub {key}: {rust_type(kind)},")
            ts_kind = "PublicKey" if kind == "pubkey" else "Uint8Array" if isinstance(kind, dict) else "bigint" if kind in {"u64", "i64"} else "number"
            ts.append(f"  {ts_key}: {ts_kind};")
            json_value = f"hex(value.{key}.as_ref())" if kind == "pubkey" else f"hex(&value.{key})" if isinstance(kind, dict) else f"value.{key}.to_string()"
            json_fields.append(f'"{ts_key}": {json_value}')
        rust.append("}")
        ts.append("}")
        json_helpers.append(f"pub fn {snake(name)}(value: &{name}) -> Value {{ json!({{{', '.join(json_fields)}}}) }}")
        rust.append(f"pub(crate) fn read_{snake(name)}(data: &[u8]) -> Result<{name}, AccountDecodeError> {{ Ok({name} {{")
        ts.extend([f"export function read{name}(data: Uint8Array): {name} {{", "  const view = new DataView(data.buffer, data.byteOffset, data.byteLength);", "  return {"])
        for field in definition["fields"]:
            key, kind, offset, width = field["name"], field["type"], field["offset"], field["width"]
            if kind == "pubkey":
                expression = f"Pubkey::new_from_array(read_array(data, {offset})?)"
                ts_expression = f"new PublicKey(data.subarray({offset}, {offset + width}))"
            elif isinstance(kind, dict):
                expression = f"read_array(data, {offset})?"
                ts_expression = f"new Uint8Array(data.subarray({offset}, {offset + width}))"
            else:
                expression = f"{kind}::from_le_bytes(read_array(data, {offset})?)"
                method = {"u8": "getUint8", "u16": "getUint16", "u32": "getUint32", "u64": "getBigUint64", "i64": "getBigInt64"}[kind]
                ts_expression = f"view.{method}({offset}{', true' if width > 1 else ''})"
            rust.append(f"{key}: {expression},")
            ts.append(f'    {field["tsName"]}: {ts_expression},')
        rust.append("}) }")
        ts.extend(["  };", "}"])
    for name, definition in value["instructions"].items():
        rust.append(f'pub const {name.upper()}_DISCRIMINATOR: [u8; 8] = {definition["discriminator"]};')
    rust.append(f'pub const RELEASE_ACCOUNT_CU_LIMIT: u32 = {value["releaseAccountCuLimit"]};')
    return {
        ROOT / "crates/setl8-sdk/src/lifecycle_generated.rs": formatted("\n".join(rust)),
        ROOT / "packages/typescript/src/lifecycle-generated.ts": "\n".join(ts) + "\n",
        ROOT / "crates/setl8-sdk/examples/support/lifecycle_json.rs": formatted("\n".join(json_helpers)),
    }


def capture(args):
    path = ROOT / "compatibility/manifest.json"
    manifest = json.loads(path.read_text())
    assert manifest["sdk_version"] == "0.1.0-dev.1", "Capture is only for extending the verified milestone 1 snapshot"
    for filename, (source, relative) in SOURCES.items():
        root = getattr(args, source)
        assert root, f"--{source} required"
        revision = subprocess.check_output(["git", "-C", str(root), "rev-parse", "HEAD"], text=True).strip()
        assert revision == manifest["sources"][source]["revision"], f"{source}: revision drift"
        data = (root / relative).read_bytes()
        assert sha(data) == manifest["sources"][source]["files_sha256"][relative], f"Unreviewed source: {relative}"
        destination = ROOT / "fixtures/upstream/lev/lifecycle" / filename
        assert not destination.exists(), f"Refusing to replace {destination}"
        destination.parent.mkdir(parents=True, exist_ok=True)
        destination.write_bytes(data)
        manifest["fixtures_sha256"][str(destination.relative_to(ROOT))] = sha(data)
    schema()
    inventory_path = ROOT / "compatibility/inventory.json"
    inventory = json.loads(inventory_path.read_text())
    for instruction in inventory["instructions"]:
        if instruction["program"] == "lev" and instruction["name"] in {"request_advance", "release_account", "close_account"}:
            instruction["status"] = "implemented"
    inventory["notes"][0] = "All current top-level instructions inventoried; lev.cancel_pass/request_advance/release_account/close_account implemented through milestone 2."
    write_json(inventory_path, inventory)
    manifest["inventory_sha256"] = sha(inventory_path.read_bytes())
    manifest["sdk_version"] = VERSION
    manifest.setdefault("implementation_milestones", []).append({"sdk_version": VERSION, "change": "Trader account reading, advancement/activity/closure instructions and lifecycle events; source protocol unchanged.", "source_revision": manifest["sources"]["lev"]["revision"]})
    write_json(path, manifest)
    generate()
    print("Captured seven unchanged source files; verified lifecycle fields, privileges, PDA seeds and documented compute requirement.")


def generate():
    for path, content in generated_files().items():
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(content)


def check():
    for path, content in generated_files().items():
        assert path.read_text() == content, f"Lifecycle binding drift: {path}"
    manifest = json.loads((ROOT / "compatibility/manifest.json").read_text())
    for filename, (source, relative) in SOURCES.items():
        data = (ROOT / "fixtures/upstream/lev/lifecycle" / filename).read_bytes()
        assert sha(data) == manifest["sources"][source]["files_sha256"][relative], f"Lifecycle evidence differs from pinned {source} source: {relative}"
    version = manifest["sdk_version"]
    candidate_path = ROOT / "compatibility/p30-candidate.json"
    if candidate_path.exists():
        from p30_evidence import validate
        validate()  # separately versioned candidate; historical evidence stays immutable
        candidate = json.loads(candidate_path.read_text())
        assert candidate["accepted_manifest_sha256"] == sha((ROOT / "compatibility/manifest.json").read_bytes())
        version = candidate["sdk_version"]
        actions_path = ROOT / "compatibility/p30-actions-candidate.json"
        if actions_path.exists():
            from p30_actions_evidence import check
            check()
            version = json.loads(actions_path.read_text())["sdk_version"]
    assert tomllib.loads((ROOT / "Cargo.toml").read_text())["workspace"]["package"]["version"] == version
    assert json.loads((ROOT / "package.json").read_text())["version"] == version
    assert json.loads((ROOT / "packages/typescript/package.json").read_text())["version"] == version
    print("Lifecycle evidence OK: source/IDL fields, source offset table, account privileges, seeds, compute requirement and generated bindings.")


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("command", choices=["capture", "generate", "check"])
    parser.add_argument("--lev", type=Path)
    parser.add_argument("--vault", type=Path)
    args = parser.parse_args()
    if args.command == "capture":
        capture(args)
    elif args.command == "generate":
        generate()
    else:
        check()


if __name__ == "__main__":
    main()
