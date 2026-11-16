"""New synthetic action/snapshot fixtures; source canonical batch bytes are never rewritten."""
import json,hashlib,struct,subprocess,argparse,copy
from pathlib import Path
from p30_vectors import b58
ROOT=Path(__file__).resolve().parents[1]
def corpus():
 desc=json.loads((ROOT/"compatibility/p30-descriptor.json").read_text());old=json.loads((ROOT/"fixtures/p30-synthetic.json").read_text())["cases"][0]
 details=json.loads(subprocess.check_output(["node","tools/p30-actions-oracle.mjs"],input="{}",text=True,cwd=ROOT))
 def claim(i=0,owed=200000000,last=0,created=0):
  c=details["claims"][i];raw=hashlib.sha256(b"account:PayoutClaim").digest()[:8]+b58(details["trader"])+b58(details["state"]["address"])+b58(desc["levProgramId"])+struct.pack("<QQQQBB",i+1,owed,created,last,0,c["bump"])
  assert len(raw)==138
  return {"address":c["address"],"owner":desc["vaultProgramId"],"data":raw.hex()}
 def patch(record,changes):
  r=copy.deepcopy(record);b=bytearray.fromhex(r["data"])
  for offset,fmt,value in changes:struct.pack_into("<"+fmt,b,offset,value)
  r["data"]=b.hex();r.pop("expected",None);return r
 spec=json.loads((ROOT/"compatibility/p30-actions-spec.json").read_text());cases=[]
 for kind in spec:
  now=1793621995;seq=0;prev=hashlib.sha256(b"SL8LEV"+b58(details["account"]["address"])).digest();phase=2 if kind in ["reject_pass","finalize_pass","touch_activity"]else 1;pending=2 if kind in ["finalize_pass","touch_activity"]else 1 if kind in ["confirm_pass","reject_pass","cancel_pass"]else 0
  batch="";markets=[];reason=0;cu=400000
  if kind in ["post_journal","report_fail"]:
   name="target_reached_flat"if kind=="post_journal"else"static_floor_fail"
   source=json.loads((ROOT/f"fixtures/upstream/lev/scenarios/{name}.json").read_text());b=next(b for b in source["batches"]if b["kind"].startswith(kind))
   batch=b["batch_bytes"];raw=bytes.fromhex(batch);seq=int.from_bytes(raw[:8],"little")-1;prev=raw[8:40];now=int(b["meta_time"]);markets=[int(x)for x in b["markets"]];cu=int(b["cu_limit"])
  records={}
  records["trading"]=patch(old["records"]["TradingAccount"],[(64,"q",2700000000),(72,"q",0),(88,"q",now-10),(104,"Q",1),(112,"Q",seq),(158,"B",0),(159,"B",phase),(160,"B",0),(161,"B",1),(162,"B",pending),(165,"B",0),(166,"B",0),(191,"q",now-3600),(199,"q",now-86400)])
  data=bytearray.fromhex(records["trading"]["data"]);data[120:152]=prev;records["trading"]["data"]=data.hex()
  records["wallet"]=patch(old["records"]["WalletProfile"],[(40,"Q",1)])
  records["config"]=patch(old["records"]["SectorConfig"],[(190,"q",0),(198,"Q",0)])
  records["ruleset"]=patch(old["records"]["RuleSet"],[])
  records["registry"]=patch(old["records"]["ProductRegistry"],[(71,"Q",0),(110,"Q",0)])
  records["traderState"]=patch(old["records"]["TraderState"],[(88,"Q",0),(96,"B",0),(97,"q",now),(105,"q",0),(113,"B",0)])
  cyc=kind in ["settle_claims","finalize_heartbeat"]
  records["vault"]=patch(old["records"]["VaultState"],[(192,"Q",1),(200,"Q",200000000),(240,"Q",1 if cyc else 0),(248,"q",0),(256,"B",int(cyc)),(257,"Q",200000000),(265,"Q",200000000),(273,"Q",1),(281,"Q",1 if kind=="finalize_heartbeat"else 0)])
  actor="9kSc8VXbUgRKwxcVaqBPnraZzE5eLT2cGP8bcqy7Kpb7"if kind in ["post_journal","report_fail","confirm_pass","reject_pass","touch_activity"]else details["trader"]if kind in ["request_advance","cancel_pass","release_account"]else desc["feeWallet"]
  cases.append({"kind":kind,"actor":actor,"cuLimit":cu,"observedSlot":"517852840","chainTime":str(now),"snapshots":records,"batchHex":batch,"markets":markets,"reason":reason,"claims":[claim()]if kind=="settle_claims"else[]})
 for count in [2,6]:
  c=copy.deepcopy(next(c for c in cases if c["kind"]=="settle_claims"));c["name"]=f"settle-{count}";c["claims"]=[claim(i)for i in range(count)];cases.append(c)
 out=json.loads(subprocess.check_output(["node","tools/p30-actions-oracle.mjs"],input=json.dumps({"cases":cases}),text=True,cwd=ROOT))
 disc=lambda n:hashlib.sha256(n.encode()).digest()[:8]
 out["provenance"]="Synthetic checked-state/ABI fixtures, not RPC captures or economic replay; canonical upstream journal batch bytes retained verbatim."
 out["claim"]=claim();out["partialClaim"]=claim(owed=100000000,last=1);out["unpaidClaim"]=claim(last=1)
 out["queueReceipt"]=(bytes([228,69,165,46,81,203,154,29])+disc("event:PassFinalized")+b58(details["account"]["address"])+struct.pack("<BBQQQQQq",2,3,200000000,1,1,200000000,200000000,1793621900)).hex()
 out["tally"]={"address":details["tally"]["address"],"owner":desc["levProgramId"],"data":(b"SL8TALLY"+bytes([1])+struct.pack("<QQ",1,200000000)).hex()}
 data=bytearray(128);data[:8]=disc("account:Market");data[8:10]=struct.pack("<H",0);data[10]=6;data[12:44]=hashlib.sha256(b"SL8FEED"+bytes([2])+b"BTC").digest();data[44:46]=struct.pack("<H",15);data[97]=details["btc"]["bump"]
 out["btc"]={"address":details["btc"]["address"],"owner":desc["levProgramId"],"data":data.hex()}
 return out
def main():
 p=argparse.ArgumentParser();p.add_argument("command",choices=["write","check"]);a=p.parse_args();obj=corpus();text=json.dumps(obj,indent=2,sort_keys=True)+"\n";out=ROOT/"fixtures/p30-actions-synthetic.json"
 if a.command=="write":
  assert not (ROOT/"compatibility/p30-actions-candidate.json").exists();out.write_text(text)
 else:assert out.read_text()==text
 print(f"Actions fixture PASS: {len(obj['cases'])} source-meta/compiler cases; untouched canonical batch bytes; claim/queue/tally/BTC shapes.")
if __name__=="__main__":main()
