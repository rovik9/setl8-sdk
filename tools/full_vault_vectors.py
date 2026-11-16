import argparse
import hashlib
import json
import random
import struct
import subprocess

from full_bindings import ROOT, schema, camel


def corpus():
    types=schema()["vault"]["types"];rng=random.Random(640046)
    keys=json.loads(subprocess.check_output(["node","tools/full-keys.mjs"],input=json.dumps([rng.randbytes(32).hex() for _ in range(256)]),text=True,cwd=ROOT))
    reverse={key["key"]:bytes.fromhex(key["hex"]) for key in keys};cursor=0
    def value(kind,index,field):
        nonlocal cursor
        if kind=="pubkey":
            record=keys[cursor%256];cursor+=1;return record["key"]
        if kind=="bool":return bool(index%2)
        if isinstance(kind,str):
            bits=int(kind[1:]);signed=kind.startswith("i");low=-(1<<(bits-1)) if signed else 0;high=(1<<(bits-int(signed)))-1
            return str([low,high,rng.randint(low,high)][index%3])
        if "vec" in kind:
            maximum=8 if field=="reset_price_bps" else 32
            return [value(kind["vec"],index+offset,field) for offset in range([0,1,maximum][index%3])]
        if "array" in kind:
            inner,length=kind["array"];return rng.randbytes(length).hex() if inner=="u8" else [value(inner,index+offset,field) for offset in range(length)]
        definition=types[kind["defined"]["name"]]
        if definition["kind"]=="enum":return definition["variants"][index%len(definition["variants"])]["name"]
        return {camel(field["name"]):value(field["type"],index+offset,field["name"]) for offset,field in enumerate(definition["fields"])}
    def pack(kind,item):
        if kind=="pubkey":return reverse[item]
        if kind=="bool":return bytes([item])
        if isinstance(kind,str):return int(item).to_bytes(int(kind[1:])//8,"little",signed=kind.startswith("i"))
        if "vec" in kind:return struct.pack("<I",len(item))+b"".join(pack(kind["vec"],entry) for entry in item)
        if "array" in kind:return bytes.fromhex(item) if kind["array"][0]=="u8" else b"".join(pack(kind["array"][0],entry) for entry in item)
        definition=types[kind["defined"]["name"]]
        if definition["kind"]=="enum":return bytes([[entry["name"] for entry in definition["variants"]].index(item)])
        return b"".join(pack(field["type"],item[camel(field["name"])]) for field in definition["fields"])
    records=[]
    for name in ["ProductRegistry","TraderState","VaultState","PayoutClaim","BondPosition","BondCapTracker"]:
        for index in range(18):
            fields=value({"defined":{"name":name}},index,name)
            if name=="ProductRegistry":fields["pauseReason"]=str(index%3)
            if name=="PayoutClaim":fields["kind"]=str(index%2)
            records.append({"kind":name,"fields":fields,"profile":"localnet" if index%2 else "default"})
    addresses=json.loads(subprocess.check_output(["node","tools/full-vault-pdas.mjs"],input=json.dumps(records),text=True,cwd=ROOT))
    sizes={"ProductRegistry":621,"TraderState":115,"VaultState":290,"PayoutClaim":138,"BondPosition":100,"BondCapTracker":57}
    output=[]
    for record,address in zip(records,addresses):
        record["fields"]["bump"]=str(address["bump"])
        raw=hashlib.sha256(f"account:{record['kind']}".encode()).digest()[:8]+pack({"defined":{"name":record["kind"]}},record["fields"])
        if record["kind"]=="ProductRegistry":raw+=rng.randbytes(sizes[record["kind"]]-len(raw))
        assert len(raw)==sizes[record["kind"]]
        output.append({"profile":record["profile"],"address":address["address"],"bump":address["bump"],"kind":record["kind"],"data":raw.hex(),"expected":{"kind":record["kind"],"value":record["fields"]}})
    return {"provenance":"SDK synthetic source-layout records; nonzero allocation padding retained in registry fixtures; not live chain captures.","accounts":output}


def main():
    parser=argparse.ArgumentParser();parser.add_argument("command",choices=["write","check"]);args=parser.parse_args();value=corpus();text=json.dumps(value,indent=2,sort_keys=True)+"\n";target=ROOT/"fixtures/full-vault.json"
    if args.command=="write":
        assert not target.exists();target.write_text(text);path=ROOT/"compatibility/manifest.json";manifest=json.loads(path.read_text());manifest["fixtures_sha256"][str(target.relative_to(ROOT))]=hashlib.sha256(target.read_bytes()).hexdigest();path.write_text(json.dumps(manifest,indent=2,sort_keys=True)+"\n")
    else:assert target.read_text()==text
    print(f"Full vault corpus OK: {len(value['accounts'])} independently packed records, all six account types.")


if __name__=="__main__":main()
