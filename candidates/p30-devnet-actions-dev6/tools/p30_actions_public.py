"""Capture only the explicitly authorized archived public RPC replies; no network/key access."""
import argparse,json,hashlib
from pathlib import Path
ROOT=Path(__file__).resolve().parents[1]
def sha(b):return hashlib.sha256(b).hexdigest()
def main():
 p=argparse.ArgumentParser();p.add_argument("command",choices=["capture","check"]);p.add_argument("--origin-result",type=Path);a=p.parse_args();target=ROOT/"fixtures/p30-day2"
 if a.command=="capture":
  assert a.origin_result and not target.exists();blob=a.origin_result.read_bytes();d=json.loads(blob)
  assert sha(blob)=="a0a2dac9a04b1c430b5bbfd993b062de2f7107abbdafcb0e6b17cea905fa7566"
  target.mkdir();meta={"origin_result_sha256":sha(blob),"classification":"archived-public-chain-evidence-not-an-app-execution","providers":{},"signatures":{}}
  for name in ["solana","onfinality"]:
   v=d["providers"][name];assert v["verified"] is True;entries={}
   for label,rec in v["responses"].items():
    path=Path(rec["file"]);assert path.suffix==".json"and "p30-day2-receipts-"in path.parent.name
    raw=path.read_bytes();assert sha(raw)==rec["sha256"];filename=f"{name}-{label}.json";(target/filename).write_bytes(raw);entries[label]={"file":filename,"sha256":sha(raw)}
    if rec["method"]=="getTransaction":meta["signatures"][label]=rec["params"][0]
   meta["providers"][name]=entries
  (target/"provenance.json").write_text(json.dumps(meta,indent=2,sort_keys=True)+"\n")
 else:
  meta=json.loads((target/"provenance.json").read_text())
  for name,v in meta["providers"].items():
   for label,rec in v.items():assert sha((target/rec["file"]).read_bytes())==rec["sha256"],(name,label)
 print("Archived public evidence hashes PASS; no RPC requests.")
if __name__=="__main__":main()
