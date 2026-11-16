import argparse
import hashlib
import json
import re
import subprocess
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
INTERFACE_ID = "setl8-sdk-dev-v1"


def digest(data):
    return hashlib.sha256(data).hexdigest()


def git(root, *args):
    return subprocess.check_output(["git", "-C", str(root), *args], text=True).strip()


def write_json(path, value):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(value, indent=2, sort_keys=True) + "\n")


def source_files(root, name):
    candidates = [root / "Cargo.toml", root / "Cargo.lock", root / "README.md"]
    if name == "lev":
        for folder in ["programs/setl8-lev-trading/src", "crates/journal-types", "crates/evaluator/src", "crates/evaluator/tests/golden", "crates/engine/src"]:
            candidates.extend((root / folder).rglob("*.rs"))
            candidates.extend((root / folder).rglob("*.json"))
            candidates.extend((root / folder).rglob("*.md"))
            candidates.extend((root / folder).rglob("Cargo.toml"))
        candidates.extend(root / path for path in [
            "docs/DESIGN.md", "handover/design-decisions.md", "handover/backend-compute-contract.md",
            "handover/news-spread-design.md", "handover/audit/STATE.md",
            "handover/verifier-formats.md", "handover/module-10.md", "handover/deploy-checklist.md",
            "config/launch.json", "config/launch-markets.toml", "tests-rs/tests/common/pass.rs",
            "crates/verifier/src/intents.rs", "crates/evaluator/tests/codec_sha.rs",
            "target/idl/setl8_lev_trading.json",
        ])
    elif name == "vault":
        candidates.extend((root / "programs/core-vault").rglob("*.rs"))
        candidates.extend(root / path for path in ["programs/core-vault/Cargo.toml", "docs/KEEPER.md", "docs/ADMIN-TOOL.md", "target/idl/core_vault.json"])
    else:
        candidates.extend((root / "src").rglob("*.rs"))
        candidates.extend(root / path for path in ["CHANGELOG.md", "docs/vault-instruction-reference.md"])
    return {str(path.relative_to(root)): digest(path.read_bytes()) for path in sorted(set(candidates)) if path.is_file()}


def snapshot(args):
    if (ROOT / "compatibility/manifest.json").exists():
        raise SystemExit("Snapshot already exists. Review upstream changes in a separate candidate SDK directory; never overwrite accepted evidence blindly.")
    manifest = {
        "schema_version": 1, "sdk_version": "0.1.0-dev.1", "interface_id": INTERFACE_ID,
        "inspected_on": "2026-10-24", "compatibility": "development-source-only",
        "deployment_verified": False, "supported_cluster": "localnet", "sources": {},
        "artifact_policy": "IDL names, addresses and discriminators checked; selected path also checked against Rust fields and Anchor event-CPI expansion. Full IDL generation provenance unavailable.",
    }
    inventory = {"schema_version": 1, "instructions": [], "accounts": {}, "events": {}, "errors": {}, "notes": [
        "All current top-level instructions are inventoried; only lev.cancel_pass is implemented in milestone 1.",
        "Vault sector CPI interfaces are a subset of the application surface.",
        "Vault Paid means accepted and queued; heartbeat settlement may be partial.",
        "Do not use historical compute defaults: consume evaluator Batch.cu_limit and Batch.tx_format.",
    ]}
    for name in ["lev", "vault", "shared"]:
        root = getattr(args, name).resolve()
        files = source_files(root, name)
        manifest["sources"][name] = {
            "revision": git(root, "rev-parse", "HEAD"), "branch": git(root, "branch", "--show-current"),
            "origin": git(root, "remote", "get-url", "origin"),
            "git_status": git(root, "status", "--porcelain=v1").splitlines(),
            "files_sha256": files,
            "source_tree_sha256": digest(json.dumps(files, sort_keys=True, separators=(",", ":")).encode()),
        }
        if name == "shared":
            manifest["sources"][name]["package_version"] = tomllib.loads((root / "Cargo.toml").read_text())["package"]["version"]
            continue
        program = "setl8_lev_trading" if name == "lev" else "core_vault"
        folder = "setl8-lev-trading" if name == "lev" else "core-vault"
        lib = root / f"programs/{folder}/src/lib.rs"
        code = lib.read_text()
        idl_path = root / f"target/idl/{program}.json"
        idl = json.loads(idl_path.read_text())
        methods = set(re.findall(r"pub fn (\w+)", code))
        assert methods == {item["name"] for item in idl["instructions"]}, f"{name}: stale IDL method names"
        address = re.search(r'declare_id!\("([^"]+)"\)', code).group(1)
        assert address == idl["address"], f"{name}: stale IDL address"
        for category, namespace in [("instructions", "global"), ("accounts", "account"), ("events", "event")]:
            for item in idl.get(category, []):
                assert item["discriminator"] == list(hashlib.sha256(f'{namespace}:{item["name"]}'.encode()).digest()[:8])
        manifest["sources"][name]["program_id"] = address
        manifest["sources"][name]["package_version"] = idl["metadata"]["version"]
        manifest["sources"][name]["idl_sha256"] = files[str(idl_path.relative_to(root))]
        manifest["sources"][name]["idl_freshness"] = "partial-source-check; generation-provenance-unverified"
        dest = ROOT / f"fixtures/upstream/{name}/idl.json"
        dest.parent.mkdir(parents=True, exist_ok=True)
        dest.write_bytes(idl_path.read_bytes())
        for item in idl["instructions"]:
            method = item["name"]
            if name == "lev":
                family = ("trader" if method in {"open_account", "reset_account", "request_advance", "cancel_pass", "release_account", "close_account"}
                          else "permissionless" if method == "finalize_pass"
                          else "evaluator" if method in {"post_journal", "report_fail", "confirm_pass", "reject_pass", "hold_account", "touch_activity"} else "admin")
            else:
                family = ("sector-cpi" if method in {"deposit_fee", "deposit_reset", "record_activity", "request_payout", "flag_trader_failed"}
                          else "depositor" if method in {"deposit_bond", "request_bond_payout"}
                          else "permissionless" if method in {"mark_abandoned", "begin_heartbeat", "settle_claims", "finalize_heartbeat", "reconcile_product"} else "admin")
            signature = re.search(rf"pub fn {method}\b[\s\S]*?-> Result<\(\)>", code).group(0)
            authorization = family
            if family == "admin":
                authorization = ("either stored admin" if name == "lev" and method in {"create_market", "update_market"}
                                 else "either stored admin to pause; both to unpause" if name == "lev" and method == "set_paused"
                                 else "both admins")
            inventory["instructions"].append({"program": name, "family": family, "authorization": authorization,
                                               "privilege_note": "IDL-declared flags only; handler authorization can require additional signer flags, especially lev admin_a/admin_b.",
                                               "status": "implemented" if name == "lev" and method == "cancel_pass" else "inventoried",
                                               "source": str(lib.relative_to(root)), "line": code[:code.index(signature)].count("\n") + 1,
                                               "source_signature": " ".join(signature.split()), **item})
        for category in ["accounts", "events", "errors"]:
            inventory[category][name] = idl.get(category, [])
        inventory.setdefault("types", {})[name] = idl.get("types", [])
        source_accounts = []
        for state_file in sorted((root / f"programs/{folder}/src/state").glob("*.rs")):
            state_code = state_file.read_text()
            for match in re.finditer(r"#\[account\]\s*pub struct (\w+)\s*\{([\s\S]*?)\n\}", state_code):
                source_accounts.append({"name": match.group(1), "source": str(state_file.relative_to(root)),
                                        "line": state_code[:match.start()].count("\n") + 1,
                                        "fields": re.findall(r"pub (\w+): ([^\n]+)", match.group(2))})
        inventory.setdefault("source_accounts", {})[name] = source_accounts
        missing = sorted({item["name"] for item in source_accounts} - {item["name"] for item in idl.get("accounts", [])})
        manifest["sources"][name]["source_accounts_missing_from_idl"] = missing
    lev = args.lev.resolve()
    copies = {
        "crates/evaluator/src/codec.rs": "crates/setl8-sdk/vendor/codec.rs",
        "programs/setl8-lev-trading/src/instructions/cancel_pass.rs": "fixtures/upstream/lev/cancel_pass.rs",
        "programs/setl8-lev-trading/src/events.rs": "fixtures/upstream/lev/events.rs",
        "programs/setl8-lev-trading/src/constants/mod.rs": "fixtures/upstream/lev/constants.rs",
        "programs/setl8-lev-trading/src/state/wallet_profile.rs": "fixtures/upstream/lev/wallet_profile.rs",
    }
    for path in sorted((lev / "crates/evaluator/tests/golden/scenarios").glob("*.json")):
        copies[str(path.relative_to(lev))] = f"fixtures/upstream/lev/scenarios/{path.name}"
    for source, destination in copies.items():
        target = ROOT / destination
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_bytes((lev / source).read_bytes())
    cases = []
    for scenario in sorted((ROOT / "fixtures/upstream/lev/scenarios").glob("*.json")):
        value = json.loads(scenario.read_text())
        for index, step in enumerate(value["steps"]):
            if step["op"] == "order":
                order = step["order"]
                cases.append({"name": f'{value["name"]}:{index}', "account": value["account"]["account"],
                              "trader": value["account"]["trader"], "nonce": step["nonce"], "order": order, "sig": step["sig"]})
    write_json(ROOT / "fixtures/orders.json", {"version": 1, "source": "upstream evaluator golden scenarios; no SDK-generated expected bytes", "cases": cases})
    registry = Path.home() / ".cargo/registry/src"
    anchor_sources = {
        "anchor-lang-0.32.2/src/event.rs": "event.rs",
        "anchor-syn-0.32.2/src/parser/accounts/event_cpi.rs": "event_cpi.rs",
        "anchor-attribute-event-0.32.2/src/lib.rs": "attribute_event.rs",
    }
    manifest["anchor_format_evidence"] = {"version": "0.32.2", "role": "matches lev Cargo.lock; unmodified crate-source snapshots for CPI prefix and appended accounts", "sources_sha256": {}}
    for source, filename in anchor_sources.items():
        matches = list(registry.glob(f"*/{source}"))
        assert len(matches) == 1, f"Expected one cached Anchor source: {source}"
        target = ROOT / "fixtures/upstream/anchor-0.32.2" / filename
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_bytes(matches[0].read_bytes())
        manifest["anchor_format_evidence"]["sources_sha256"][source] = digest(target.read_bytes())
    artifact_paths = list((ROOT / "fixtures").rglob("*")) + list((ROOT / "crates/setl8-sdk/vendor").rglob("*"))
    manifest["fixtures_sha256"] = {str(path.relative_to(ROOT)): digest(path.read_bytes()) for path in sorted(artifact_paths) if path.is_file()}
    write_json(ROOT / "compatibility/inventory.json", inventory)
    manifest["inventory_sha256"] = digest((ROOT / "compatibility/inventory.json").read_bytes())
    write_json(ROOT / "compatibility/manifest.json", manifest)
    generate()
    print(f'Snapshotted {len(cases)} signed orders, 11 original scenarios, {len(inventory["instructions"])} instruction interfaces.')


def generated_files():
    idl = json.loads((ROOT / "fixtures/upstream/lev/idl.json").read_text())
    ix = next(item for item in idl["instructions"] if item["name"] == "cancel_pass")
    event = next(item for item in idl["events"] if item["name"] == "PassCancelled")
    schema = {
        "interfaceId": INTERFACE_ID, "orderLen": 48, "messageLen": 93,
        "levProgramId": idl["address"],
        "vaultProgramId": json.loads((ROOT / "fixtures/upstream/vault/idl.json").read_text())["address"],
        "cancelPassDiscriminator": ix["discriminator"], "passCancelledDiscriminator": event["discriminator"],
        "eventCpiTag": list((0x1D9ACB512EA545E4).to_bytes(8, "little")),
    }
    rust = "\n".join([
        f'pub const INTERFACE_ID: &str = "{INTERFACE_ID}";',
        f'pub const LEV_PROGRAM_ID: &str = "{schema["levProgramId"]}";',
        f'pub const VAULT_PROGRAM_ID: &str = "{schema["vaultProgramId"]}";',
        f'pub const CANCEL_PASS_DISCRIMINATOR: [u8; 8] = {schema["cancelPassDiscriminator"]};',
        f'pub const PASS_CANCELLED_DISCRIMINATOR: [u8; 8] = {schema["passCancelledDiscriminator"]};',
        f'pub const EVENT_CPI_TAG: [u8; 8] = {schema["eventCpiTag"]};', "",
    ])
    typescript = "export const protocol = " + json.dumps(schema, indent=2) + " as const;\n"
    return {ROOT / "crates/setl8-sdk/src/generated.rs": rust, ROOT / "packages/typescript/src/generated.ts": typescript}


def generate():
    for path, content in generated_files().items():
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(content)


def refresh_docs(args):
    root = args.lev.resolve()
    manifest_path = ROOT / "compatibility/manifest.json"
    manifest = json.loads(manifest_path.read_text())
    previous = manifest["sources"]["lev"]
    revision = git(root, "rev-parse", "HEAD")
    assert revision != previous["revision"], "No new upstream revision"
    changed = git(root, "diff", "--name-only", previous["revision"], revision).splitlines()
    reviewed = {"handover/design-decisions.md", "handover/news-spread-design.md", "handover/audit/STATE.md"}
    assert changed and set(changed) <= reviewed, "Only the explicitly reviewed handover documentation may be refreshed"
    assert not git(root, "diff", "HEAD", "--name-only"), "Upstream tracked working tree must be clean"
    current = source_files(root, "lev")
    drift = [key for key in set(current) | set(previous["files_sha256"]) if current.get(key) != previous["files_sha256"].get(key)]
    assert set(drift) <= reviewed, "Protocol/code drift requires a new candidate snapshot"
    manifest.setdefault("inspection_history", []).append({"source": "lev", "from_revision": previous["revision"],
        "to_revision": revision, "reviewed_paths": changed,
        "finding": "Documentation-only updates: news-spread design remains PROPOSED; no implemented protocol or fixture changes."})
    previous["revision"] = revision
    previous["files_sha256"] = current
    previous["source_tree_sha256"] = digest(json.dumps(current, sort_keys=True, separators=(",", ":")).encode())
    previous["git_status"] = git(root, "status", "--porcelain=v1").splitlines()
    write_json(manifest_path, manifest)
    print(f"Recorded reviewed documentation-only revision {revision}; immutable fixtures unchanged.")


def check(args):
    manifest = json.loads((ROOT / "compatibility/manifest.json").read_text())
    for relative, expected in manifest["fixtures_sha256"].items():
        assert digest((ROOT / relative).read_bytes()) == expected, f"Fixture changed: {relative}"
    assert digest((ROOT / "compatibility/inventory.json").read_bytes()) == manifest["inventory_sha256"]
    for path, content in generated_files().items():
        assert path.read_text() == content, f"Generated binding drift: {path}"
    idl = json.loads((ROOT / "fixtures/upstream/lev/idl.json").read_text())
    cancel = next(item for item in idl["instructions"] if item["name"] == "cancel_pass")
    assert [(item["name"], item.get("signer", False), item.get("writable", False)) for item in cancel["accounts"]] == [
        ("trader", True, False), ("trading_account", False, True), ("event_authority", False, False), ("program", False, False)]
    assert cancel["args"] == []
    code = (ROOT / "fixtures/upstream/lev/cancel_pass.rs").read_text()
    assert "#[event_cpi]" in code
    assert re.findall(r"pub (\w+):", code) == ["trader", "trading_account"]
    assert re.search(r"pub trader: Signer<'info>", code)
    assert re.search(r"#\[account\(\s*mut,\s*seeds = \[ACCT_SEED, trading_account.trader.as_ref\(\), &trading_account.challenge_id.to_le_bytes\(\)\]", code)
    assert 'pub const ACCT_SEED: &[u8] = b"acct";' in (ROOT / "fixtures/upstream/lev/constants.rs").read_text()
    anchor_prefix = (ROOT / "fixtures/upstream/anchor-0.32.2/event.rs").read_text()
    assert "pub const EVENT_IX_TAG: u64 = 0x1d9acb512ea545e4;" in anchor_prefix
    anchor_accounts = (ROOT / "fixtures/upstream/anchor-0.32.2/event_cpi.rs").read_text()
    assert 'name: "event_authority"' in anchor_accounts and 'b"__event_authority"' in anchor_accounts
    assert anchor_accounts.index('pub #authority_name: AccountInfo') < anchor_accounts.index('pub program: AccountInfo')
    anchor_event = (ROOT / "fixtures/upstream/anchor-0.32.2/attribute_event.rs").read_text()
    assert "let disc = anchor_lang::event::EVENT_IX_TAG_LE;" in anchor_event
    assert ".chain(inner_data.into_iter())" in anchor_event
    events = (ROOT / "fixtures/upstream/lev/events.rs").read_text()
    assert re.search(r"#\[event\]\s*pub struct PassCancelled\s*\{\s*pub account: Pubkey,\s*pub phase: u8,\s*pub time: i64,\s*\}", events)
    event_type = next(item for item in idl["types"] if item["name"] == "PassCancelled")
    assert event_type["type"]["fields"] == [{"name": "account", "type": "pubkey"}, {"name": "phase", "type": "u8"}, {"name": "time", "type": "i64"}]
    cases = json.loads((ROOT / "fixtures/orders.json").read_text())["cases"]
    assert len(cases) > 0
    reconstructed = []
    for scenario in sorted((ROOT / "fixtures/upstream/lev/scenarios").glob("*.json")):
        value = json.loads(scenario.read_text())
        for index, step in enumerate(value["steps"]):
            if step["op"] == "order":
                reconstructed.append({"name": f'{value["name"]}:{index}', "account": value["account"]["account"],
                                      "trader": value["account"]["trader"], "nonce": step["nonce"], "order": step["order"], "sig": step["sig"]})
    assert cases == reconstructed
    for name in ["lev", "vault", "shared"]:
        root = getattr(args, name)
        if root:
            expected = manifest["sources"][name]
            assert git(root, "rev-parse", "HEAD") == expected["revision"], f"{name}: revision drift"
            current = source_files(root, name)
            drift = sorted(key for key in set(current) | set(expected["files_sha256"]) if current.get(key) != expected["files_sha256"].get(key))
            assert not drift, f"{name}: source drift {drift}"
    print(f'Evidence OK: {len(cases)} signed source orders, selected source/IDL path, generated bindings and snapshot hashes.')


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("command", choices=["snapshot", "check", "generate", "refresh-reviewed-docs"])
    for name in ["lev", "vault", "shared"]:
        parser.add_argument(f"--{name}", type=Path)
    args = parser.parse_args()
    if args.command == "snapshot":
        assert all(getattr(args, name) for name in ["lev", "vault", "shared"])
        snapshot(args)
    elif args.command == "generate":
        generate()
    elif args.command == "refresh-reviewed-docs":
        assert args.lev, "--lev is required"
        refresh_docs(args)
    else:
        check(args)


if __name__ == "__main__":
    main()
