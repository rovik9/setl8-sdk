import argparse
import hashlib
import json
import random
import struct
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
TRADING_FIELDS = ["trader", "challengeId", "sizeS", "createdAt", "b", "qTally", "lockUntil", "lastBatchTime", "lastActivityPushed", "nextRequestId", "seq", "journalHash", "tradesClosed", "rulesetVersion", "status", "phase", "latch", "flat", "passPending", "vetoes", "bump", "tightOn", "held", "r", "gPeak", "lLevel", "passRequestedAt", "passProposedAt"]
WALLET_FIELDS = ["trader", "nextChallengeId", "activeCount", "bump", "banned", "heldCount", "pad"]
PASS_FIELDS = ["account", "phase", "amount", "b", "seq", "journalHash", "time"]
ABANDONED_FIELDS = ["account", "trader", "time"]


def disc(namespace, name):
    return hashlib.sha256(f"{namespace}:{name}".encode()).digest()[:8]


def encoded(layout, names, values, prefix):
    raw = prefix + struct.pack(layout, *values)
    expected = {name: value.hex() if isinstance(value, bytes) else str(value) for name, value in zip(names, values)}
    return {"data": raw.hex(), "expected": expected}


def generate():
    rng = random.Random(0x5E718A)
    identities = [{"trader": hashlib.sha256(f"setl8-sdk-lifecycle-{index}".encode()).hexdigest(), "challengeId": str(challenge)} for index, challenge in enumerate([0, 1, 0x0102030405060708, (1 << 64) - 1, 0, 1] + [rng.getrandbits(64) for _ in range(64)])]
    addresses = json.loads(subprocess.check_output(["node", "tools/lifecycle-pdas.mjs"], input=json.dumps(identities), text=True, cwd=ROOT))
    output = []
    for index, (identity, pdas) in enumerate(zip(identities, addresses)):
        trader = bytes.fromhex(identity["trader"])
        challenge = int(identity["challengeId"])
        unsigned = [0, (1 << 64) - 1, (1 << 53) + 1, 0x0102030405060708, 1, (1 << 64) - 1][index] if index < 6 else rng.getrandbits(64)
        signed = [0, -(1 << 63), (1 << 63) - 1, -1, -9007199254740993, 9007199254740993][index] if index < 6 else rng.randrange(-(1 << 63), 1 << 63)
        hash_bytes = hashlib.sha256(trader).digest()
        values = [trader, challenge, unsigned, signed, signed, signed, signed, signed, signed, unsigned, unsigned, hash_bytes, (1 << 32) - 1, 65535,
                  index % 4, index % 5 + 1, index % 2, (index + 1) % 2, index % 4, 255, pdas["tradingAccount"]["bump"], index % 2, (index + 1) % 2, signed, signed, signed, signed, signed]
        trading = encoded("<32sQQqqqqqqQQ32sIH9Bqqqqq", TRADING_FIELDS, values, disc("account", "TradingAccount"))
        wallet = encoded("<32sQ4B4s", WALLET_FIELDS, [trader, unsigned, 255, pdas["wallet"]["bump"], index % 2, 255, bytes([1, 2, 3, 255])], disc("account", "WalletProfile"))
        event_account = hashlib.sha256(trader + b"event").digest()
        tag = (0x1D9ACB512EA545E4).to_bytes(8, "little")
        requested = encoded("<32sBQqQ32sq", PASS_FIELDS, [event_account, index % 5 + 1, unsigned, signed, unsigned, hash_bytes, signed], tag + disc("event", "PassRequested"))
        abandoned = encoded("<32s32sq", ABANDONED_FIELDS, [event_account, trader, signed], tag + disc("event", "AccountAbandoned"))
        assert len(bytes.fromhex(trading["data"])) == 207
        assert len(bytes.fromhex(wallet["data"])) == 56
        output.append({"name": f"lifecycle:{index}", **identity, "pdas": pdas, "tradingAccount": trading, "walletProfile": wallet, "passRequested": requested, "accountAbandoned": abandoned})
    return {"version": 1, "provenance": "SDK synthetic boundary/seeded cases, independently packed with Python struct; layouts verified against unchanged source and its explicit TradingAccount offset table. PDA oracle uses web3.js without importing the SDK. These are not chain captures or upstream-generated vectors.", "cases": output}


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("command", choices=["write", "check"])
    args = parser.parse_args()
    destination = ROOT / "fixtures/lifecycle.json"
    result = json.dumps(generate(), indent=2, sort_keys=True) + "\n"
    if args.command == "write":
        assert not destination.exists(), "Refusing to replace accepted vectors"
        destination.write_text(result)
        manifest_path = ROOT / "compatibility/manifest.json"
        manifest = json.loads(manifest_path.read_text())
        manifest["fixtures_sha256"][str(destination.relative_to(ROOT))] = hashlib.sha256(result.encode()).hexdigest()
        manifest_path.write_text(json.dumps(manifest, indent=2, sort_keys=True) + "\n")
    else:
        assert destination.read_text() == result, "Independent lifecycle vector drift"
    print("Independent lifecycle vectors OK: 70 cases, 280 account/event byte records.")


if __name__ == "__main__":
    main()
