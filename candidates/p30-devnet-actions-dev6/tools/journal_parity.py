import json
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]


def main():
    cases = json.loads((ROOT / "fixtures/journal.json").read_text())["cases"]
    payload = json.dumps(cases)
    rust = json.loads(subprocess.check_output(["cargo", "run", "--locked", "--quiet", "--example", "journal_parity"], input=payload, text=True, cwd=ROOT))
    ts = json.loads(subprocess.check_output(["node", "packages/typescript/test/journal-parity.mjs"], input=payload, text=True, cwd=ROOT))
    assert len(rust) == len(ts) == len(cases)
    for index, (case, rust_value, ts_value) in enumerate(zip(cases, rust, ts)):
        assert rust_value == ts_value, f"Journal language mismatch {index} {case['kind']}"
        assert (rust_value is not None) == case["valid"], f"Journal acceptance mismatch {index}"
        if case["valid"]:
            assert rust_value["bytes"] == case["bytes"]
            if "hash" in case:
                assert rust_value["hash"] == case["hash"]
    print(f"Journal parity PASS: {len(cases)} original/boundary/malformed cases; typed values, exact bytes and original hashes agree.")


if __name__ == "__main__": main()
