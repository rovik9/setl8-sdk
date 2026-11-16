"""Independent synthetic P30 corpus. Does not capture or mutate chain/owner data."""
import argparse,hashlib,json,struct,subprocess
from pathlib import Path
ROOT=Path(__file__).resolve().parents[1]
def b58(s):
 alphabet="123456789ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz";n=0
 for c in s:n=n*58+alphabet.index(c)
 return n.to_bytes(32,"big")
def camel(s):return s.split("_")[0]+"".join(x.title()for x in s.split("_")[1:])
def corpus():
 d=json.loads((ROOT/"compatibility/p30-descriptor.json").read_text())
 lev={x["name"]:x["type"]for x in json.loads((ROOT/"fixtures/upstream/lev/idl.json").read_text())["types"]}
 vault=json.loads((ROOT/"compatibility/bindings-schema.json").read_text())["vault"]["types"]
 types={**lev,**vault}
 def zero(kind):
  if kind=="pubkey":return "11111111111111111111111111111111"
  if kind=="bool":return False
  if isinstance(kind,str):return "0"
  if "array"in kind:return [zero(kind["array"][0])for _ in range(kind["array"][1])]
  if "vec"in kind:return []
  t=types[kind["defined"]["name"]]
  if t["kind"]=="enum":return t["variants"][0]["name"]
  return {camel(f["name"]):zero(f["type"])for f in t["fields"]}
 def pack(kind,v):
  if kind=="pubkey":return b58(v)
  if kind=="bool":return bytes([v])
  if isinstance(kind,str):return int(v).to_bytes(int(kind[1:])//8,"little",signed=kind.startswith("i"))
  if "array"in kind:return b"".join(pack(kind["array"][0],x)for x in v)
  if "vec"in kind:return struct.pack("<I",len(v))+b"".join(pack(kind["vec"],x)for x in v)
  t=types[kind["defined"]["name"]]
  if t["kind"]=="enum":return bytes([[x["name"]for x in t["variants"]].index(v)])
  return b"".join(pack(f["type"],v[camel(f["name"])])for f in t["fields"])
 params=[]
 for i in range(8):
  x={"challengeId":str([0,1,2**53+1,2**64-1][i%4]),"tierIndex":i%10,"mint":"usdc"if i<4 else "usdt","priorityFee":[None,"0",str(2**64-1)][i%3]}
  if i==0:x["trader"]="7urBRSkXz6jAoz7j4QnVjgWWVLUxV6nzjZxNEWhxkLeF"
  else:x["traderHex"]=hashlib.sha256(f"p30-synthetic-{i}".encode()).hexdigest()
  params.append(x)
 cases=json.loads(subprocess.check_output(["node","tools/p30-oracle.mjs"],input=json.dumps(params),text=True,cwd=ROOT))
 for i,c in enumerate(cases):
  records={}
  def record(name,updates,pda,program):
   v=zero({"defined":{"name":name}});v.update(updates);v["bump"]=str(c["pdas"][pda]["bump"])
   raw=hashlib.sha256(f"account:{name}".encode()).digest()[:8]+pack({"defined":{"name":name}},v)
   if name=="ProductRegistry":raw+=bytes([0xA5])*(621-len(raw))
   records[name]={"data":raw.hex(),"address":c["pdas"][pda]["address"],"owner":d[program],"expected":v}
  minimum=str(-(2**63));maximum=str(2**64-1)
  record("WalletProfile",{"trader":c["trader"],"nextChallengeId":c["challengeId"],"activeCount":"1","banned":str(i%2)},"wallet","levProgramId")
  genesis=hashlib.sha256(b"SL8LEV"+b58(c["pdas"]["tradingAccount"]["address"])).digest()
  record("TradingAccount",{"trader":c["trader"],"challengeId":c["challengeId"],"sizeS":"2500000000","phase":str(i%5+1),"status":str(i%4),"passPending":str(i%4),"flat":"1","b":minimum,"seq":maximum,"rulesetVersion":"1","journalHash":[str(x)for x in genesis]},"tradingAccount","levProgramId")
  record("SectorConfig",{"adminA":d["levAdminA"],"adminB":d["levAdminB"],"evaluator":"9kSc8VXbUgRKwxcVaqBPnraZzE5eLT2cGP8bcqy7Kpb7","vaultProgram":d["vaultProgramId"],"sl8Wallet":d["feeWallet"],"currentRuleset":"1","marketCount":"22","passDelaySecs":"86400","windowSecs":"86400","maxPayoutPerWindow":"100000000000","windowStart":minimum,"windowTotal":maximum,"paused":str(i%2)},"config","levProgramId")
  record("RuleSet",{"version":"1","feeBps":"40","tierCount":"10","ladderLen":"5","tierSize":[str(x*1000000)for x in [2500,5000,10000,15000,20000,25000,50000,75000,100000,200000]],"tierCost":[str(x*1000000)for x in [30,55,99,145,189,235,489,689,859,1599]],"resetLadderBps":["10000","11500","12000","12750","13000"]},"ruleset","levProgramId")
  record("ProductRegistry",{"productProgramId":d["levProgramId"],"challengeSizes":[{"size":"2500000000","cost":"30000000"}],"feeSplitBps":"6500","maxPayoutCount":"4","active":True,"totalRequestsEmitted":maximum,"resetPriceBps":["10000","11500","12000","12750","13000"],"pauseReason":str(i%3)},"registry","vaultProgramId")
  record("TraderState",{"traderWallet":c["trader"],"productProgramId":d["levProgramId"],"challengeId":c["challengeId"],"accountSize":"2500000000","status":["Active","Graduated","Failed","Abandoned"][i%4],"lastActivityTimestamp":minimum,"payoutCount":maximum,"resetUsed":bool(i%2)},"traderState","vaultProgramId")
  record("VaultState",{"usdcMint":d["usdcMint"],"usdtMint":d["usdtMint"],"usdcPool":d["usdcPool"],"usdtPool":d["usdtPool"],"sl8Wallet":d["vaultSl8Wallet"],"openClaimsCount":maximum,"floorUpdatedAt":minimum},"vaultState","vaultProgramId")
  opened=zero({"defined":{"name":"Opened"}});opened.update({"account":c["pdas"]["tradingAccount"]["address"],"trader":c["trader"],"challengeId":c["challengeId"],"sizeS":"2500000000","tierIndex":str(c["tierIndex"]),"phase":"1","rulesetVersion":"1","genesisHash":[str(x)for x in genesis],"time":minimum})
  raw=bytes([228,69,165,46,81,203,154,29])+hashlib.sha256(b"event:Opened").digest()[:8]+pack({"defined":{"name":"Opened"}},opened)
  c["opened"]={"data":raw.hex(),"expected":opened};c["records"]=records
 return {"provenance":"Synthetic records packed independently in Python from immutable IDL/source schema; official Solana PDA/meta/message oracle imports no SDK. Not live account captures or economic simulation.","cases":cases}
def main():
 p=argparse.ArgumentParser();p.add_argument("command",choices=["write","check"]);a=p.parse_args()
 value=corpus();target=ROOT/"fixtures/p30-synthetic.json";s=json.dumps(value,indent=2,sort_keys=True)+"\n"
 if a.command=="write":
  assert not target.exists();target.write_text(s)
 else:assert target.read_text()==s
 print(f"P30 corpus reproducible: {len(value['cases'])} purchases, {len(value['cases'])*7} account records, {len(value['cases'])} receipts.")
if __name__=="__main__":main()
