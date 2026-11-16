import argparse
import hashlib
import json
import re
from pathlib import Path

from lifecycle_evidence import ROOT, camel, formatted, sha, write_json

VENDOR = ROOT / "crates/setl8-sdk/vendor/journal-types"


def schema():
    text = (VENDOR / "src/types.rs").read_text()
    body = re.search(r"pub enum JournalEvent \{(.*?)\n\}", text, re.S).group(1)
    variants = [(name, re.findall(r"(\w+): ([^,\n]+),?", fields)) for name, fields in re.findall(r"(\w+) \{(.*?)\}", body, re.S)]
    enums = {}
    source = (VENDOR / "src/enums.rs").read_text()
    for name, body in re.findall(r"(\w+) \{ ((?:\w+ = \d+(?:, )?)+) \}", source):
        enums[name] = [(name, int(value)) for name, value in re.findall(r"(\w+) = (\d+)", body)]
    assert len(variants) == 9 and len(enums) == 5
    return variants, enums


def generated():
    variants, enums = schema()
    ts = ['import { Reader, DecodeError } from "./wire.js";', 'import { Writer } from "./journal-wire.js";']
    for name, values in enums.items():
        ts += [f"export type Journal{name} = " + " | ".join(str(value) for _, value in values) + ";"]
    ts += ["export type JournalEvent ="]
    helpers = ["use serde_json::{json, Value};", "use setl8_sdk::journal::*;", 'fn hex(data: &[u8]) -> String { data.iter().map(|byte| format!("{byte:02x}")).collect() }', "pub fn event(value: &JournalEvent) -> Value { match value {"]
    for name, fields in variants:
        members = []
        normalized = [f'"type": "{name}"']
        for key, kind in fields:
            ts_kind = f"Journal{kind}" if kind in enums else "Uint8Array" if kind == "[u8; 32]" else "bigint" if kind in {"u64", "i64"} else "boolean" if kind == "bool" else "number"
            members += [f"{camel(key)}: {ts_kind}"]
            expr = f"{key}.as_u8().to_string()" if kind in enums else f"hex({key})" if kind == "[u8; 32]" else key if kind == "bool" else f"{key}.to_string()"
            normalized += [f'"{camel(key)}": {expr}']
        ts += [f'| {{ type: "{name}"; ' + "; ".join(members) + " }"]
        helpers += [f"JournalEvent::{name} {{ {', '.join(key for key, _ in fields)} }} => json!({{{', '.join(normalized)}}}),"]
    ts += [";", "export function readJournalEvent(reader: Reader): JournalEvent { switch (reader.u8()) {"]
    for tag, (name, fields) in enumerate(variants):
        ts += [f'case {tag}: return {{ type: "{name}",']
        for key, kind in fields:
            expr = f"readEnum(reader, {len(enums[kind])}) as Journal{kind}" if kind in enums else "reader.take(32)" if kind == "[u8; 32]" else f"reader.{kind}()"
            ts += [f"{camel(key)}: {expr},"]
        ts += ["};"]
    ts += ['default: throw new DecodeError("InvalidValue"); } }', "function readEnum(reader: Reader, count: number): number { const value = reader.u8(); if (value >= count) throw new DecodeError(\"InvalidValue\"); return value; }", "export function writeJournalEvent(writer: Writer, value: JournalEvent): void { switch (value.type) {"]
    for tag, (name, fields) in enumerate(variants):
        ts += [f'case "{name}": writer.u8({tag});']
        for key, kind in fields:
            expression = f"value.{camel(key)}"
            if kind in enums:
                ts += [f'if (!Number.isSafeInteger({expression}) || {expression} < 0 || {expression} >= {len(enums[kind])}) throw new RangeError("Invalid {kind}"); writer.u8({expression});']
            elif kind == "[u8; 32]":
                ts += [f"writer.fixed({expression}, 32);"]
            else:
                ts += [f"writer.{kind}({expression});"]
        ts += ["break;"]
    ts += ['default: throw new RangeError("Unknown journal event"); } }']
    helpers += ["} }", 'pub fn proof(value: &PriceProof) -> Value { json!({"source": value.source.to_string(), "feedId": hex(&value.feed_id), "timestampNs": value.timestamp_ns.to_string(), "quantizedValue": value.quantized_value.to_string(), "signedUpdate": hex(&value.signed_update)}) }', 'pub fn batch(value: &JournalBatch) -> Value { json!({"firstSeq": value.first_seq.to_string(), "prevHash": hex(&value.prev_hash), "events": value.events.iter().map(event).collect::<Vec<_>>(), "proofs": value.proofs.iter().map(proof).collect::<Vec<_>>()}) }']
    return {ROOT / "packages/typescript/src/journal-generated.ts": "\n".join(ts) + "\n", ROOT / "crates/setl8-sdk/examples/support/journal_json.rs": formatted("\n".join(helpers))}


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("command", choices=["capture", "generate", "check"])
    parser.add_argument("--lev", type=Path)
    args = parser.parse_args()
    path = ROOT / "compatibility/manifest.json"
    manifest = json.loads(path.read_text())
    if args.command == "capture":
        assert args.lev
        files = manifest["sources"]["lev"]["files_sha256"]
        for relative, digest in files.items():
            if relative.startswith("crates/journal-types/"):
                data = (args.lev / relative).read_bytes()
                assert sha(data) == digest
                target = VENDOR / Path(relative).relative_to("crates/journal-types")
                assert not target.exists() or target.read_bytes() == data
                target.parent.mkdir(parents=True, exist_ok=True)
                target.write_bytes(data)
                manifest["fixtures_sha256"][str(target.relative_to(ROOT))] = sha(data)
        write_json(path, manifest)
    for target, content in generated().items():
        if args.command == "check":
            assert target.read_text() == content, f"Journal binding drift: {target}"
        else:
            target.write_text(content)
    if args.command == "check":
        for relative, digest in manifest["sources"]["lev"]["files_sha256"].items():
            if relative.startswith("crates/journal-types/"):
                assert sha((VENDOR / Path(relative).relative_to("crates/journal-types")).read_bytes()) == digest
        print("Journal evidence OK: complete canonical crate unchanged, TS variants generated from source.")


if __name__ == "__main__":
    main()
