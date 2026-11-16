import json
import struct
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]


def expected_instruction(case, definition):
    pdas = case["pdas"]
    slots = {"trader": pdas["trader"], "trading_account": pdas["tradingAccount"]["address"], "wallet": pdas["wallet"]["address"],
             "config": pdas["config"]["address"], "sector_authority": pdas["sectorAuthority"]["address"], "vault_program": pdas["vault"],
             "product_registry": pdas["productRegistry"]["address"], "vault_trader_state": pdas["vaultTraderState"]["address"],
             "event_authority": pdas["eventAuthority"]["address"], "program": pdas["program"]}
    return {"program": pdas["program"], "data": bytes(definition["discriminator"]).hex(),
            "accounts": [[slots[account["name"]], account.get("signer", False), account.get("writable", False)] for account in definition["accounts"]]}


def main():
    cases = json.loads((ROOT / "fixtures/lifecycle.json").read_text())["cases"]
    payload = json.dumps(cases)
    rust = json.loads(subprocess.check_output(["cargo", "run", "--quiet", "--locked", "--example", "lifecycle_parity"], input=payload, text=True, cwd=ROOT))
    typescript = json.loads(subprocess.check_output(["node", "packages/typescript/test/lifecycle-parity.mjs"], input=payload, text=True, cwd=ROOT))
    idl = json.loads((ROOT / "fixtures/upstream/lev/idl.json").read_text())
    assert len(cases) == len(rust) == len(typescript) == 70
    for case, rust_case, ts_case in zip(cases, rust, typescript):
        assert rust_case == ts_case, f'{case["name"]}: language mismatch'
        for kind in ["tradingAccount", "walletProfile", "passRequested", "accountAbandoned"]:
            assert rust_case[kind] == case[kind]["expected"], f'{case["name"]}: independent {kind} mismatch'
        for name, actual in rust_case["pdas"].items():
            assert actual == case["pdas"][name], f'{case["name"]}: PDA mismatch {name}'
        for name, actual in rust_case["instructions"].items():
            definition = next(value for value in idl["instructions"] if value["name"] == name)
            assert actual == expected_instruction(case, definition), f'{case["name"]}: source-checked IDL instruction mismatch {name}'
        assert rust_case["plan"] == {"instructions": [
            {"program": "ComputeBudget111111111111111111111111111111", "accounts": [], "data": (b"\x02" + struct.pack("<I", 400000)).hex()},
            rust_case["instructions"]["release_account"]], "requiredSigners": [case["pdas"]["trader"]], "computeUnitLimit": 400000}
    print(json.dumps({"lifecycle_cases": 70, "independent_account_event_records": 280, "instruction_comparisons": 210,
                      "PDA_comparisons": 490, "budget_plans": 70, "result": "pass"}, indent=2))


if __name__ == "__main__":
    main()
