import argparse
import hashlib
import json
import random
import re
import struct
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
FORMATS = {"u8": "B", "u16": "H", "u32": "I", "u64": "Q", "i64": "q", "bool": "?"}


def camel(value):
    first, *rest = value.split("_")
    return first + "".join(part.title() for part in rest)


def definitions():
    texts = [(ROOT / "fixtures/upstream/lev/events.rs").read_text()]
    texts += [(ROOT / "fixtures/upstream/extended" / name).read_text() for name in ["sector_config.rs", "rule_set.rs", "market.rs", "vault_state.rs"]]
    result = {}
    for text in texts:
        for name, body in re.findall(r"pub struct (\w+)\s*\{(.*?)\n\}", text, re.S):
            result[name] = re.findall(r"pub (\w+): ([^,\n]+),", body)
    return result


def build():
    rng = random.Random(830031)
    layouts = definitions()
    def field(kind, index):
        if kind == "Pubkey":
            raw = rng.randbytes(32)
            return raw, raw.hex()
        if kind == "Vec<u8>":
            raw = rng.randbytes([0, 1, 17, 128, 256][index % 5])
            return struct.pack("<I", len(raw)) + raw, raw.hex()
        if kind.startswith("["):
            inner, count = re.fullmatch(r"\[(.+); (\d+)\]", kind).groups()
            entries = [field(inner, index + offset) for offset in range(int(count))]
            raw = b"".join(entry[0] for entry in entries)
            return raw, raw.hex() if inner == "u8" else [entry[1] for entry in entries]
        if kind in FORMATS:
            if kind == "bool":
                value = bool(index % 2)
            else:
                bits = int(kind[1:])
                low = -(1 << (bits - 1)) if kind[0] == "i" else 0
                high = (1 << (bits - (kind[0] == "i"))) - 1
                value = [low, high, 0, rng.randint(low, high)][index % 4]
            return struct.pack("<" + FORMATS[kind], value), value if kind == "bool" else str(value)
        return record(kind, index, {})
    def record(name, index, overrides):
        payload, expected, offsets = b"", {}, {}
        for offset, (key, kind) in enumerate(layouts[name]):
            offsets[key] = len(payload)
            if key in overrides:
                value = overrides[key]
                raw = bytes.fromhex(value) if kind == "Pubkey" else struct.pack("<" + FORMATS[kind], value)
                normalized = value if kind == "Pubkey" or kind == "bool" else str(value)
            else:
                raw, normalized = field(kind, index + offset)
            payload += raw
            expected[camel(key)] = normalized
        return payload, expected
    admin_source = (ROOT / "fixtures/upstream/extended/vault_admin.rs").read_text()
    inputs = []
    for index in range(24):
        profile = "localnet" if index % 2 else "default"
        cfg = 'feature = "localnet"' if profile == "localnet" else 'not(feature = "localnet")'
        admins = [re.search(re.escape(f"#[cfg({cfg})]") + rf'\s*pub const {name}: Pubkey = pubkey!\("([^"]+)"', admin_source).group(1) for name in ["SL8_ADMIN_PUBKEY", "ROV_ADMIN_PUBKEY"]]
        value = {key: rng.randbytes(32).hex() for key in ["trader", "mint", "traderTokenAccount", "vaultSl8TokenAccount", "feeTokenAccount"]}
        value.update({"rulesetVersion": [0, 65535, 1, rng.randrange(65536)][index % 4], "marketId": [0, 65535, 127, rng.randrange(65536)][index % 4], "nextChallengeId": str([0, (1 << 64) - 1, 1 << 63, rng.getrandbits(64)][index % 4]), "previousChallengeId": str(rng.getrandbits(64)), "tierIndex": [0, 255, 9, rng.randrange(256)][index % 4], "vaultBuildProfile": profile, "admins": admins})
        inputs.append(value)
    oracle = json.loads(subprocess.check_output(["node", "tools/extended-pdas.mjs"], input=json.dumps(inputs), text=True, cwd=ROOT))
    cases = []
    event_names = re.findall(r"#\[event\]\s*pub struct (\w+)", (ROOT / "fixtures/upstream/lev/events.rs").read_text())
    for index, (value, derived) in enumerate(zip(inputs, oracle)):
        records = {}
        overrides = {
            "SectorConfig": {"bump": derived["pdas"]["config"]["bump"], "paused": index % 2, "vault_program": derived["vaultHex"]},
            "RuleSet": {"bump": derived["pdas"]["ruleset"]["bump"], "version": value["rulesetVersion"], "tier_count": 1 + index % 10, "ladder_len": 1 + index % 5},
            "Market": {"bump": derived["pdas"]["market"]["bump"], "market_id": value["marketId"], "class": index % 8, "status": index % 3, "session_count": index % 7},
            "VaultState": {"bump": derived["pdas"]["vaultState"]["bump"]},
        }
        for name in [*overrides, *event_names]:
            raw, expected = record(name, index, overrides.get(name, {}))
            event = name in event_names
            discriminator = hashlib.sha256(f"{'event' if event else 'account'}:{name}".encode()).digest()[:8]
            header = (bytes.fromhex("e445a52e51cb9a1d") if event else b"") + discriminator
            records[name] = {"data": (header + raw).hex(), "expected": expected}
        cases.append({"name": f"synthetic-{index}", "input": value, **derived, "records": records})
    return {"provenance": "SDK synthetic, independently packed from unmodified Rust source field declarations; not upstream vectors or chain captures.", "cases": cases}


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("command", choices=["write", "check"])
    args = parser.parse_args()
    path = ROOT / "fixtures/extended.json"
    text = json.dumps(build(), indent=2, sort_keys=True) + "\n"
    if args.command == "write":
        assert not path.exists()
        path.write_text(text)
        manifest_path = ROOT / "compatibility/manifest.json"
        manifest = json.loads(manifest_path.read_text())
        manifest["fixtures_sha256"]["fixtures/extended.json"] = hashlib.sha256(path.read_bytes()).hexdigest()
        manifest_path.write_text(json.dumps(manifest, indent=2, sort_keys=True) + "\n")
    else:
        assert path.read_text() == text, "Independent extended vectors changed"
        print("Extended synthetic corpus OK: 24 cases, 96 account records and 576 CPI event records packed from source.")


if __name__ == "__main__":
    main()
