import json
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT=Path(__file__).resolve().parents[1]


def run(command,**options):
    return subprocess.check_output(command,cwd=ROOT,text=True,**options)


def main():
    assert sys.version_info >= (3,11),"Python 3.11+ is required"
    subprocess.run(["npm","ci","--ignore-scripts"],cwd=ROOT,check=True)
    subprocess.run(["npm","run","check"],cwd=ROOT,check=True)
    package=json.loads(run(["npm","pack","--dry-run","--json","--ignore-scripts","--workspace","@setl8/sdk"]))[0]
    assert package["files"] and all(entry["path"]=="package.json" or entry["path"].startswith("dist/") for entry in package["files"])
    with tempfile.TemporaryDirectory(prefix="setl8-sdk-ci-") as scratch:
        directories=[Path(scratch)/name for name in ["a","b"]]
        manifests=[]
        for output in directories:
            run(["python3","tools/release.py","--output",str(output)])
            manifests.append(json.loads((output/"release-manifest.json").read_text()))
        assert manifests[0]==manifests[1]
        archive=manifests[0]["archive"]
        assert (directories[0]/archive).read_bytes()==(directories[1]/archive).read_bytes()
    print("CI gate PASS: locked checks, package allowlist and deterministic source archives.")


if __name__=="__main__":main()
