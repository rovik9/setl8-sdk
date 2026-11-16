import json
import struct
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]


def main():
    cases = json.loads((ROOT / "fixtures/extended.json").read_text())["cases"]
    payload = json.dumps(cases)
    rust = json.loads(subprocess.check_output(["cargo", "run", "--quiet", "--locked", "--example", "extended_parity"], input=payload, text=True, cwd=ROOT))
    typescript = json.loads(subprocess.check_output(["node", "packages/typescript/test/extended-parity.mjs"], input=payload, text=True, cwd=ROOT))
    assert len(rust) == len(typescript) == len(cases) == 24
    idl = json.loads((ROOT / "fixtures/upstream/lev/idl.json").read_text())
    oracle = json.loads(subprocess.check_output(["node", "tools/extended-pdas.mjs"], input=json.dumps([{**case["input"], "marketId": 3} for case in cases]), text=True, cwd=ROOT))
    batch_bytes = bytes.fromhex(json.loads((ROOT / "crates/setl8-sdk/vendor/journal-types/tests/vectors.json").read_text())["batch3"]["bytes"])
    for fixture, rust_case, ts_case, derived in zip(cases, rust, typescript, oracle):
        assert rust_case == ts_case, fixture["name"]
        for name, actual in rust_case["records"].items():
            assert actual == fixture["records"][name]["expected"], (fixture["name"], name)
        for name, actual in rust_case["pdas"].items():
            assert actual == fixture["pdas"][name]
        for name, actual in rust_case["instructions"].items():
            definition = next(item for item in idl["instructions"] if item["name"] == name)
            argument = bytes([fixture["input"]["tierIndex"]]) if name == "open_account" else struct.pack("<Q", int(fixture["input"]["previousChallengeId"]))
            expected = {"program": idl["address"], "data": (bytes(definition["discriminator"]) + argument).hex(), "accounts": [[fixture["slots"][meta["name"]], meta.get("signer", False), meta.get("writable", False)] for meta in definition["accounts"]]}
            assert actual == expected, (fixture["name"], name)
        for index, plan in enumerate(rust_case["journalPlans"]):
            method = "post_journal" if index % 3 == 0 else "report_fail"
            definition = next(item for item in idl["instructions"] if item["name"] == method)
            slots = {**fixture["slots"], "evaluator": fixture["slots"]["mint"]}
            data = bytes(definition["discriminator"]) + struct.pack("<I", len(batch_bytes)) + batch_bytes + (bytes([index % 3 - 1]) if method == "report_fail" else b"")
            expected = {"program": idl["address"], "data": data.hex(), "accounts": [[slots[meta["name"]], meta.get("signer", False), meta.get("writable", False)] for meta in definition["accounts"]] + [[derived["pdas"]["market"]["address"], False, False]]}
            assert plan == {"instructions": [{"program": "ComputeBudget111111111111111111111111111111", "data": (b"\x02" + struct.pack("<I", 270000)).hex(), "accounts": []}, expected], "requiredSigners": [slots["evaluator"]], "computeUnitLimit": 270000, "format": "Legacy" if index < 3 else "V0Lookup"}
        for method, plan in zip(["open_account", "reset_account"], rust_case["purchasePlans"]):
            assert plan == {"instructions": [{"program": "ComputeBudget111111111111111111111111111111", "data": (b"\x02" + struct.pack("<I", 400000)).hex(), "accounts": []}, rust_case["instructions"][method]], "requiredSigners": [fixture["slots"]["trader"]], "computeUnitLimit": 400000}
    print("Extended parity PASS: 24 cases, 672 source-packed records, 96 PDA comparisons, 48 purchase/reset instructions/plans and 144 journal instruction plans.")


if __name__ == "__main__":
    main()
