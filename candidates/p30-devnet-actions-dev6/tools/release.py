import argparse
import gzip
import hashlib
import io
import json
import tarfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
ROOT_FILES = [".gitignore", ".graphifyignore", ".node-version", ".npmrc", "Cargo.toml", "Cargo.lock", "rust-toolchain.toml", "package.json", "package-lock.json", "README.md", "AGENTS.md"]
FOLDERS = [".github", "crates", "packages", "compatibility", "fixtures", "tools", "docs"]


def sha256(data):
    return hashlib.sha256(data).hexdigest()


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--output", type=Path, default=ROOT / "work/release")
    args = parser.parse_args()
    manifest = json.loads((ROOT / "compatibility/manifest.json").read_text())
    version = json.loads((ROOT / "package.json").read_text())["version"]
    candidate_path = ROOT / "compatibility/p30-candidate.json"
    if (ROOT / "compatibility/p30-actions-candidate.json").exists():
        from p30_actions_evidence import check
        check()
        candidate_path = ROOT / "compatibility/p30-actions-candidate.json"
    candidate = json.loads(candidate_path.read_text()) if candidate_path.exists() else None
    if version != manifest["sdk_version"]:
        assert candidate and candidate["sdk_version"] == version, "Versioned candidate evidence required"
        assert candidate["deployment_verified"] is False
    prefix = f"setl8-sdk-{version}"
    files = [ROOT / name for name in ROOT_FILES if (ROOT / name).is_file()]
    for folder in FOLDERS:
        files.extend(path for path in (ROOT / folder).rglob("*") if path.is_file() and not any(part in {"node_modules", "dist", "target", "__pycache__", ".DS_Store"} for part in path.relative_to(ROOT).parts))
    buffer = io.BytesIO()
    with gzip.GzipFile(fileobj=buffer, mode="wb", mtime=0, filename="") as compressed:
        with tarfile.open(fileobj=compressed, mode="w", format=tarfile.PAX_FORMAT) as archive:
            for path in sorted(files):
                assert not path.is_symlink(), f"Refusing symlink: {path}"
                data = path.read_bytes()
                entry = tarfile.TarInfo(f"{prefix}/{path.relative_to(ROOT).as_posix()}")
                entry.size = len(data)
                entry.mode = 0o644
                entry.mtime = 0
                entry.uid = entry.gid = 0
                entry.uname = entry.gname = ""
                archive.addfile(entry, io.BytesIO(data))
    args.output.mkdir(parents=True, exist_ok=True)
    payload = buffer.getvalue()
    filename = f"{prefix}.tar.gz"
    (args.output / filename).write_bytes(payload)
    (args.output / "SHA256SUMS").write_text(f"{sha256(payload)}  {filename}\n")
    result = {"sdk_version": version, "source_files": len(files), "archive": filename, "sha256": sha256(payload),
              "compatibility_manifest_sha256": sha256((ROOT / "compatibility/manifest.json").read_bytes()),
              "cargo_lock_sha256": sha256((ROOT / "Cargo.lock").read_bytes()),
              "npm_lock_sha256": sha256((ROOT / "package-lock.json").read_bytes()), "deployment_verified": False}
    if candidate:
        result["candidate_manifest_sha256"] = sha256(candidate_path.read_bytes())
        result["candidate_status"] = candidate["status"]
        result["profile_id"] = candidate["profile_id"]
    (args.output / "release-manifest.json").write_text(json.dumps(result, indent=2, sort_keys=True) + "\n")
    print(json.dumps(result, indent=2))


if __name__ == "__main__":
    main()
