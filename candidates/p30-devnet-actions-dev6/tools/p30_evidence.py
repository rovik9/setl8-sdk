"""Check candidate provenance without modifying accepted pins or reading owner/key files."""
import argparse,hashlib,json,re,tomllib
from pathlib import Path
ROOT=Path(__file__).resolve().parents[1]
BASE_MANIFEST="37fddcf5f344faa84c82a373368ba6a3bde2a2a5b7d0ec9a2724fdad579e99ad"
BASE_ARCHIVE="5acde8df3fc4be31dbcb80106b7a7d491a5e60bd8d37d67da62dda0d19e33fbd"
TARGET=ROOT/"compatibility/p30-candidate.json"
def sha(p):return hashlib.sha256(p.read_bytes()).hexdigest()
def sources():
 names=[".gitignore",".graphifyignore",".node-version",".npmrc","Cargo.toml","Cargo.lock","rust-toolchain.toml","package.json","package-lock.json","README.md","AGENTS.md"]
 result={ROOT/x for x in names}
 for folder in [".github","crates","packages","compatibility","fixtures","tools","docs"]:
  result.update(p for p in (ROOT/folder).rglob("*")if p.is_file() and not any(x in {"node_modules","dist","target","__pycache__",".DS_Store"}for x in p.relative_to(ROOT).parts))
 return sorted(p for p in result if p!=TARGET)
def validate():
 assert sha(ROOT/"compatibility/manifest.json")==BASE_MANIFEST,"Historical compatibility manifest changed"
 old=json.loads((ROOT/"compatibility/manifest.json").read_text());assert old["sdk_version"]=="0.1.0-dev.4" and old["deployment_verified"] is False
 for p,h in old["fixtures_sha256"].items():assert sha(ROOT/p)==h,p
 assert sha(ROOT/"compatibility/inventory.json")==old["inventory_sha256"]
 d=json.loads((ROOT/"compatibility/p30-descriptor.json").read_text())
 rust=(ROOT/"crates/setl8-sdk/src/p30_descriptor.rs").read_text().split("];",1)[0]
 assert dict(re.findall(r'\(\s*"([^"]+)"\s*,\s*"([^"]+)"\s*,?\s*\)',rust))==d,"Rust descriptor drift"
 ts=(ROOT/"packages/typescript/src/p30-descriptor.ts").read_text()
 assert json.loads(re.search(r'Object.freeze\((\{[\s\S]*\}) as const\);',ts).group(1))==d,"TS descriptor drift"
 schema=json.loads((ROOT/"compatibility/p30-descriptor.schema.json").read_text())
 assert set(schema["required"])==set(d) and not schema["additionalProperties"]
 assert {k:v["const"]for k,v in schema["properties"].items()}==d
 version=tomllib.loads((ROOT/"Cargo.toml").read_text())["workspace"]["package"]["version"]
 assert version in {"0.1.0-dev.5","0.1.0-dev.6"}
 for p in ["package.json","packages/typescript/package.json"]:assert json.loads((ROOT/p).read_text())["version"]==version
 assert not any("evaluator" in k.lower() or "key_file" in k.lower() or "path" in k.lower() for k in d),"Operational fields refused"
 return d,{p.relative_to(ROOT).as_posix():sha(p)for p in sources()}
def main():
 p=argparse.ArgumentParser();p.add_argument("command",choices=["snapshot","check"]);a=p.parse_args()
 if tomllib.loads((ROOT/"Cargo.toml").read_text())["workspace"]["package"]["version"]=="0.1.0-dev.6":
  assert a.command=="check","Use the separate p30_actions_evidence snapshot, preserving dev.5 evidence"
  from p30_actions_evidence import check
  check();return
 d,hashes=validate()
 if a.command=="snapshot":
  value={"schema_version":1,"sdk_version":"0.1.0-dev.5","status":"experimental-candidate-awaiting-origin-review","profile_id":d["profileId"],"wire_interface_id":d["wireInterfaceId"],"deployment_verified":False,"runtime_release_accepted":False,"consumer_repinned":False,"fresh_rpc_admission_implemented":False,"base_archive_sha256":BASE_ARCHIVE,"accepted_manifest_sha256":BASE_MANIFEST,"descriptor_sha256":sha(ROOT/"compatibility/p30-descriptor.json"),"scope":["unsigned-open-account","checked-account-reads","opened-receipt-correlation"],"historical_abi_revisions":{x:old["revision"] for x,old in json.loads((ROOT/"compatibility/manifest.json").read_text())["sources"].items()},"source_sha256":hashes}
  TARGET.write_text(json.dumps(value,indent=2,sort_keys=True)+"\n")
 else:
  value=json.loads(TARGET.read_text());assert value["source_sha256"]==hashes,"Candidate source hashes/file list changed"
  assert value["descriptor_sha256"]==sha(ROOT/"compatibility/p30-descriptor.json")
  assert value["sdk_version"]=="0.1.0-dev.5" and value["profile_id"]==d["profileId"]
  assert value["deployment_verified"] is False and value["runtime_release_accepted"] is False and value["consumer_repinned"] is False
 print(f"P30 evidence {a.command} PASS: {len(hashes)} candidate source hashes; accepted manifest and {len(json.loads((ROOT/'compatibility/manifest.json').read_text())['fixtures_sha256'])} immutable fixtures retained.")
if __name__=="__main__":main()
