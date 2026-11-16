import json
import subprocess
from full_bindings import ROOT


def main():
    instructions=json.loads((ROOT/"fixtures/full-bindings.json").read_text())["instructions"]
    accounts=json.loads((ROOT/"fixtures/full-vault.json").read_text())["accounts"]
    payload=json.dumps({"instructions":instructions,"accounts":accounts})
    rust=json.loads(subprocess.check_output(["cargo","run","--quiet","--locked","--example","full_parity"],input=payload,text=True,cwd=ROOT))
    ts=json.loads(subprocess.check_output(["node","packages/typescript/test/full-parity.mjs"],input=payload,text=True,cwd=ROOT))
    assert rust==ts,"Full binding language mismatch"
    for fixture,actual in zip(instructions,rust["instructions"]):
        assert actual=={"name":fixture["name"],"args":fixture["expectedArgs"],"data":fixture["data"],"metas":fixture["expectedMetas"]},(fixture["program"],fixture["name"])
    for fixture,actual in zip(accounts,rust["accounts"]):assert actual==fixture["expected"],fixture["kind"]
    print(f"Full parity PASS: {len(instructions)} instruction cases across 43 methods and {len(accounts)} vault records.")


if __name__=="__main__":main()
