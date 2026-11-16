"""Separate dev.6 provenance; accepted manifests and upstream snapshots remain immutable."""
import argparse,hashlib,json,re,tomllib
from pathlib import Path
from p30_evidence import ROOT,sha,sources,validate as base_validate
TARGET=ROOT/'compatibility/p30-actions-candidate.json'
BASE_CANDIDATE='012c1d9bc861d89b3898b3fc1597d2cfa3c6aae4f18b524fa906ed1fc7f70b0b'
BASE_DESCRIPTOR='077ff530b2e8b48e676622dd1d5b1369e9c99d5c3ddcd8e5e7edd315783bd6b6'
BASE_ARCHIVE='b95cd2ccc6351c393e98db4acd069df7df23ee027e155d85b04c5559fec4e84f'
def validate():
 base_validate()
 assert sha(ROOT/'compatibility/p30-candidate.json')==BASE_CANDIDATE
 assert sha(ROOT/'compatibility/p30-descriptor.json')==BASE_DESCRIPTOR
 old=json.loads((ROOT/'compatibility/p30-candidate.json').read_text())
 for p,h in old['source_sha256'].items():
  if p.startswith(('fixtures/','crates/setl8-sdk/vendor/')):assert sha(ROOT/p)==h,p
 assert tomllib.loads((ROOT/'Cargo.toml').read_text())['workspace']['package']['version']=='0.1.0-dev.6'
 d=json.loads((ROOT/'compatibility/p30-actions-descriptor.json').read_text())
 rs=(ROOT/'crates/setl8-sdk/src/p30_actions_spec.rs').read_text()
 assert dict(re.findall(r'\(\s*"([^"]+)"\s*,\s*"([^"]+)"\s*,?\s*\)',rs.split('];',1)[0]))==d
 ts=(ROOT/'packages/typescript/src/p30-actions-spec.ts').read_text()
 assert json.loads(re.search(r'Object.freeze\((\{[\s\S]*?\}) as const\);',ts).group(1))==d
 schema=json.loads((ROOT/'compatibility/p30-actions-descriptor.schema.json').read_text())
 assert set(schema['required'])==set(d) and schema['additionalProperties'] is False
 assert {k:v['const'] for k,v in schema['properties'].items()}==d
 spec=json.loads((ROOT/'compatibility/p30-actions-spec.json').read_text())
 assert json.loads(ts.split('export const actionSpecs = ',1)[1].rsplit(' as const;',1)[0])==spec
 abi=json.loads((ROOT/'compatibility/bindings-schema.json').read_text())
 for name,value in spec.items():
  assert value['discriminator']==list(hashlib.sha256(('global:'+name).encode()).digest()[:8])
  if name=='touch_activity':
   source=(ROOT/'fixtures/upstream/full/lev/programs/setl8-lev-trading/src/instructions/activity.rs').read_text().split('pub struct TouchActivity',1)[1].split('/// Evaluator only',1)[0]
   fields=re.findall(r'pub (\w+):',source)
   assert fields==[x[0] for x in value['accounts'][:-2]]
   assert 'pub evaluator: Signer' in source and value['accounts'][0]==['evaluator',True,False]
   reference=next(i for i in abi['lev']['instructions'] if i['name']=='release_account')
   assert value['accounts'][1:]==[[a['name'],a.get('signer',False),a.get('writable',False)]for a in reference['accounts'][1:]]
   assert value['args']==[]
  else:
   reference=next(i for i in abi[value['program']]['instructions'] if i['name']==name)
   assert value['discriminator']==reference['discriminator'] and value['args']==reference['args']
   assert value['accounts']==[[a['name'],a.get('signer',False),a.get('writable',False)] for a in reference['accounts']]
  variant=''.join(x.title() for x in name.split('_'))
  branch=re.search(variant+r'\s*=>\s*\(\s*(true|false)\s*,\s*\[([^\]]+)\]\s*,\s*&\s*\[([\s\S]*?)\]\s*,?\s*\)',rs)
  assert branch,name
  assert (branch[1]=='true')==(value['program']=='lev')
  assert [int(x.strip())for x in branch[2].split(',')if x.strip()]==value['discriminator']
  assert [[n,s=='true',w=='true']for n,s,w in re.findall(r'\(\s*"([^"]+)"\s*,\s*(true|false)\s*,\s*(true|false)\s*\)',branch[3])]==value['accounts'],name
 files=set(sources());files.add(ROOT/'compatibility/p30-candidate.json');files.discard(TARGET)
 return d,{p.relative_to(ROOT).as_posix():sha(p)for p in sorted(files)}
def check():
 d,hashes=validate();v=json.loads(TARGET.read_text());assert v['sdk_version']=='0.1.0-dev.6' and v['source_sha256']==hashes,'dev.6 source file/hash drift'
 assert v['profile_id']==d['profileId'] and v['base_candidate_manifest_sha256']==BASE_CANDIDATE
 assert v['deployment_verified'] is False and v['runtime_release_accepted'] is False and v['consumer_repinned'] is False
 print(f'P30 actions evidence PASS: {len(hashes)} source hashes, 13 source-scoped actions; accepted snapshots unchanged.')
def main():
 p=argparse.ArgumentParser();p.add_argument('command',choices=['snapshot','check']);a=p.parse_args()
 if a.command=='snapshot':
  assert not TARGET.exists(),'Do not silently refresh sealed candidate; remove only after explicit review of changes.'
  d,h=validate();v={'schema_version':1,'sdk_version':'0.1.0-dev.6','profile_id':d['profileId'],'status':'experimental-candidate-awaiting-origin-review','deployment_verified':False,'runtime_release_accepted':False,'consumer_repinned':False,'base_archive_sha256':BASE_ARCHIVE,'base_candidate_manifest_sha256':BASE_CANDIDATE,'accepted_manifest_sha256':sha(ROOT/'compatibility/manifest.json'),'descriptor_sha256':sha(ROOT/'compatibility/p30-actions-descriptor.json'),'operational_consumer_allowlist':['post_journal'],'source_sha256':h};TARGET.write_text(json.dumps(v,indent=2,sort_keys=True)+'\n')
 else:check()
if __name__=='__main__':main()
