import argparse
import hashlib
import json
import random
import struct
import subprocess
from pathlib import Path

from full_bindings import ROOT, schema, camel


def corpus():
    data = schema(); rng = random.Random(430064)
    public_keys = json.loads(subprocess.check_output(["node", "tools/full-keys.mjs"], input=json.dumps([rng.randbytes(32).hex() for _ in range(128)]), text=True, cwd=ROOT))
    key_index = 0
    def value(kind, types, index):
        nonlocal key_index
        if kind == "pubkey":
            record = public_keys[key_index % len(public_keys)]; key_index += 1
            return bytes.fromhex(record["hex"]), record["key"], record["key"]
        if kind == "bytes":
            raw = rng.randbytes([0, 1, 8, 100][index % 4]); return struct.pack("<I", len(raw))+raw, raw.hex(), raw.hex()
        if kind == "bool":
            flag = bool(index % 2); return bytes([flag]), flag, flag
        if isinstance(kind, str):
            bits = int(kind[1:]); signed = kind.startswith("i")
            low = -(1 << (bits-1)) if signed else 0; high = (1 << (bits-int(signed)))-1
            number = [low, high, rng.randint(low,high), 1][index % 4]
            normalized = str(number); application = normalized if bits==64 else number
            return number.to_bytes(bits//8,"little",signed=signed), application, normalized
        if "array" in kind or "vec" in kind:
            inner = kind["array"][0] if "array" in kind else kind["vec"]
            count = kind["array"][1] if "array" in kind else [0, 1, 8, 32][index % 4]
            entries = [value(inner,types,index+offset) for offset in range(count)]
            raw = b"".join(item[0] for item in entries)
            if "array" in kind and inner == "u8": return raw,raw.hex(),raw.hex()
            return (struct.pack("<I",count) if "vec" in kind else b"")+raw,[item[1] for item in entries],[item[2] for item in entries]
        definition = types[kind["defined"]["name"]]
        if definition["kind"] == "enum":
            tag = index % len(definition["variants"]); name = definition["variants"][tag]["name"]
            return bytes([tag]),name,name
        return fields(definition["fields"],types,index)
    def fields(definition,types,index):
        raw=b""; inputs={}; expected={}
        for offset,field in enumerate(definition):
            encoded,application,normalized=value(field["type"],types,index+offset)
            raw+=encoded; inputs[camel(field["name"])]=application; expected[camel(field["name"])]=normalized
        return raw,inputs,expected
    instructions=[]
    for program,program_data in data.items():
        for definition in program_data["instructions"]:
            for index in range(12):
                encoded,args,expected=fields(definition["args"],program_data["types"],index)
                accounts={camel(account["name"]):account.get("address",public_keys[(index+offset)%128]["key"]) for offset,account in enumerate(definition["accounts"])}
                approval=["both","adminA","adminB"][index%3]
                dynamic=program=="lev" and any(account["name"]=="admin_a" for account in definition["accounts"])
                if dynamic and not (definition["name"] in {"create_market","update_market"} or (definition["name"]=="set_paused" and args["paused"])): approval="both"
                remaining=[]
                if definition["name"] in {"post_journal","report_fail"}:
                    remaining=[{"pubkey":public_keys[100+offset]["key"],"isSigner":False,"isWritable":False} for offset in range(index%9)]
                if definition["name"]=="settle_claims":
                    remaining=[{"pubkey":public_keys[100+offset]["key"],"isSigner":False,"isWritable":True} for offset in range(3*(1+index%6))]
                metas=[]
                for account in definition["accounts"]:
                    signer=account.get("signer",False)
                    if dynamic and account["name"] in {"admin_a","admin_b"}: signer=approval != ("adminB" if account["name"]=="admin_a" else "adminA")
                    metas.append([accounts[camel(account["name"])],signer,account.get("writable",False)])
                metas += [[meta["pubkey"],meta["isSigner"],meta["isWritable"]] for meta in remaining]
                instructions.append({"program":program,"name":definition["name"],"args":args,"expectedArgs":expected,"accounts":accounts,"approval":approval,"remaining":remaining,"data":(bytes(definition["discriminator"])+encoded).hex(),"expectedMetas":metas})
    return {"provenance":"SDK synthetic independently packed Borsh args; source/IDL checked; not executed transactions.","instructions":instructions}


def main():
    parser=argparse.ArgumentParser(); parser.add_argument("command",choices=["write","check"]); args=parser.parse_args()
    value=corpus(); text=json.dumps(value,indent=2,sort_keys=True)+"\n"; target=ROOT/"fixtures/full-bindings.json"
    if args.command=="write":
        assert not target.exists(); target.write_text(text)
        path=ROOT/"compatibility/manifest.json"; manifest=json.loads(path.read_text()); manifest["fixtures_sha256"][str(target.relative_to(ROOT))]=hashlib.sha256(target.read_bytes()).hexdigest(); path.write_text(json.dumps(manifest,indent=2,sort_keys=True)+"\n")
    else: assert target.read_text()==text
    print(f"Full instruction corpus OK: {len(value['instructions'])} independent argument/account cases across all 43 methods.")


if __name__=="__main__": main()
