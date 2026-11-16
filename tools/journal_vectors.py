import argparse
import hashlib
import json
import random
import struct
from pathlib import Path

from journal_evidence import ROOT, VENDOR, schema


def corpus():
    vectors = json.loads((VENDOR / "tests/vectors.json").read_text())
    cases = []
    for name, event in vectors["events"].items():
        for field in ["bytes", "bytes_noproof"]:
            if field not in event:
                continue
            value = {"kind": "event", "bytes": event[field], "valid": True, "seq": str(event["seq"]), "previous": vectors["genesis"]["hash"]}
            expected = "next_hash_noproof" if field == "bytes_noproof" else "next_hash_with_proof" if "next_hash_with_proof" in event else "next_hash"
            value["hash"] = event[expected]
            if expected == "next_hash_with_proof":
                proof_index = bytes.fromhex(event[field])[-1]
                value["proof"] = vectors["proofs"][["src2", "src3"][proof_index]]["bytes"]
            cases.append(value)
    for proof in vectors["proofs"].values():
        cases.append({"kind": "proof", "bytes": proof["bytes"], "valid": True, "hash": proof["digest"]})
    cases.append({"kind": "batch", "bytes": vectors["batch3"]["bytes"], "valid": True})
    originals = list(cases)
    for original in originals:
        raw = bytes.fromhex(original["bytes"])
        for length in range(len(raw)):
            cases.append({"kind": original["kind"], "bytes": raw[:length].hex(), "valid": False})
        cases.append({"kind": original["kind"], "bytes": (raw + b"\x00").hex(), "valid": False})
    variants, enums = schema()
    rng = random.Random(724002)
    for tag, (_, fields) in enumerate(variants):
        for index in range(32):
            raw = bytes([tag])
            for name, kind in fields:
                if kind in enums:
                    raw += bytes([rng.randrange(len(enums[kind]))])
                elif kind == "[u8; 32]":
                    raw += rng.randbytes(32)
                elif kind == "bool":
                    raw += bytes([index % 2])
                else:
                    width = int(kind[1:])
                    low = -(1 << (width - 1)) if kind.startswith("i") else 0
                    high = (1 << (width - int(kind.startswith("i")))) - 1
                    number = [low, high, rng.randint(low, high)][index % 3]
                    raw += number.to_bytes(width // 8, "little", signed=kind.startswith("i"))
            cases.append({"kind": "event", "bytes": raw.hex(), "valid": True})
    for index in range(32):
        number = [-(1 << 127), (1 << 127) - 1, -1, 0, rng.randint(-(1 << 127), (1 << 127) - 1)][index % 5]
        update = rng.randbytes([0, 1, 512][index % 3])
        raw = bytes([index]) + rng.randbytes(32) + struct.pack("<Q", rng.getrandbits(64)) + number.to_bytes(16, "little", signed=True) + struct.pack("<I", len(update)) + update
        cases.append({"kind": "proof", "bytes": raw.hex(), "valid": True})
    for tag in range(9, 256):
        cases.append({"kind": "event", "bytes": (bytes([tag]) + bytes(128)).hex(), "valid": False})
    return {"provenance": "Original canonical journal vectors plus SDK-generated boundary/truncation cases; not chain captures.", "genesis": vectors["genesis"], "cases": cases}


def main():
    parser = argparse.ArgumentParser(); parser.add_argument("command", choices=["write", "check"]); args = parser.parse_args()
    path = ROOT / "fixtures/journal.json"
    value = corpus(); text = json.dumps(value, indent=2, sort_keys=True) + "\n"
    if args.command == "write":
        assert not path.exists(); path.write_text(text)
        manifest_path = ROOT / "compatibility/manifest.json"; manifest = json.loads(manifest_path.read_text())
        manifest["fixtures_sha256"]["fixtures/journal.json"] = hashlib.sha256(path.read_bytes()).hexdigest()
        manifest_path.write_text(json.dumps(manifest, indent=2, sort_keys=True) + "\n")
    else:
        assert path.read_text() == text
    print(f"Journal corpus: {len(value['cases'])} valid/malformed cases, original hashes and i128 boundaries.")


if __name__ == "__main__": main()
