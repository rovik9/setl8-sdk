import argparse
import json
import re
from pathlib import Path

from lifecycle_evidence import ROOT, source_struct, formatted, sha, write_json

SOURCES = {
    "post_journal.rs": "programs/setl8-lev-trading/src/instructions/post_journal.rs",
    "report_fail.rs": "programs/setl8-lev-trading/src/instructions/report_fail.rs",
    "evaluator_types.rs": "crates/evaluator/src/types.rs",
}


def generated():
    idl = json.loads((ROOT / "fixtures/upstream/lev/idl.json").read_text())
    definitions = {}
    for method, struct in [("post_journal", "PostJournal"), ("report_fail", "ReportFail")]:
        source = (ROOT / "fixtures/upstream/extended" / f"{method}.rs").read_text()
        body = re.sub(r"//[^\n]*", "", source_struct(source, struct))
        fields, start = [], 0
        for match in re.finditer(r"pub (\w+): ([^\n]+),", body):
            fields.append((match.group(1), "Signer<" in match.group(2), bool(re.search(r"\bmut\b", body[start:match.start()]))))
            start = match.end()
        assert f"#[event_cpi]\n#[derive(Accounts)]\npub struct {struct}" in source
        fields += [("event_authority", False, False), ("program", False, False)]
        entry = next(item for item in idl["instructions"] if item["name"] == method)
        assert fields == [(item["name"], item.get("signer", False), item.get("writable", False)) for item in entry["accounts"]]
        assert entry["args"] == [{"name": "batch_bytes", "type": "bytes"}] + ([{"name": "reason", "type": "u8"}] if method == "report_fail" else [])
        assert "batch_bytes: Vec<u8>" in source
        definitions[method] = entry
    metadata = (ROOT / "fixtures/upstream/extended/evaluator_types.rs").read_text()
    assert all(text in metadata for text in ["pub cu_limit: u64", "pub tx_format: TxFormat", "pub markets: Vec<u16>", "V0Lookup", "Legacy"])
    rust = "\n".join(f"pub const {method.upper()}_DISCRIMINATOR: [u8; 8] = {entry['discriminator']};" for method, entry in definitions.items())
    return {ROOT / "crates/setl8-sdk/src/journal_instructions_generated.rs": formatted(rust), ROOT / "packages/typescript/src/journal-instructions-generated.ts": "export const journalInstructions = " + json.dumps(definitions, indent=2) + " as const;\n"}


def main():
    parser = argparse.ArgumentParser(); parser.add_argument("command", choices=["capture", "check", "generate"]); parser.add_argument("--lev", type=Path); args = parser.parse_args()
    path = ROOT / "compatibility/manifest.json"; manifest = json.loads(path.read_text())
    for name, relative in SOURCES.items():
        target = ROOT / "fixtures/upstream/extended" / name
        if args.command == "capture":
            data = (args.lev / relative).read_bytes()
            assert sha(data) == manifest["sources"]["lev"]["files_sha256"][relative]
            assert not target.exists() or target.read_bytes() == data
            target.write_bytes(data)
            manifest["fixtures_sha256"][str(target.relative_to(ROOT))] = sha(data)
        else:
            assert sha(target.read_bytes()) == manifest["sources"]["lev"]["files_sha256"][relative]
    if args.command == "capture":
        inventory_path = ROOT / "compatibility/inventory.json"; inventory = json.loads(inventory_path.read_text())
        for item in inventory["instructions"]:
            if item["program"] == "lev" and item["name"] in {"post_journal", "report_fail"}: item["status"] = "implemented"
        inventory["notes"][0] = "Eight lev builders implemented: all six trader methods plus post_journal/report_fail; other top-level instructions inventoried."
        write_json(inventory_path, inventory); manifest["inventory_sha256"] = sha(inventory_path.read_bytes())
        write_json(path, manifest)
    for target, text in generated().items():
        if args.command == "check": assert target.read_text() == text, f"Journal instruction drift: {target}"
        else: target.write_text(text)
    print("Journal instruction evidence OK: source/IDL privileges, outer byte-vector arguments, evaluator metadata.")


if __name__ == "__main__": main()
