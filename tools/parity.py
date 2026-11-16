import hashlib
import json
import random
import struct
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
FIELDS = ["kind", "market", "side", "qty", "priceE12", "slE12", "tpE12", "targetNonce", "clientTime"]
LAYOUT = struct.Struct("<BHBQQQQIq")


def main():
    source = json.loads((ROOT / "fixtures/orders.json").read_text())["cases"]
    cases = []

    def add(name, values, account, nonce, challenge, expected=None):
        encoded = LAYOUT.pack(*values)
        if expected is not None:
            assert encoded.hex() == expected
        event = bytes.fromhex("e445a52e51cb9a1d76a39fe382616c4c") + account + bytes([values[0]]) + struct.pack("<q", values[-1])
        cases.append({"name": name, "fields": {name: str(value) for name, value in zip(FIELDS, values)},
                      "account": account.hex(), "nonce": str(nonce), "challengeId": str(challenge), "event": event.hex(),
                      "expectedOrder": encoded.hex(), "expectedMessage": (b"SL8LEV|" + account + b"|" + struct.pack("<I", nonce) + b"|" + encoded).hex()})

    for case in source:
        add(case["name"], LAYOUT.unpack(bytes.fromhex(case["order"])), bytes.fromhex(case["account"]), int(case["nonce"]), 0, case["order"])
    for kind in range(6):
        for side in range(2):
            for time in [-(1 << 63), -1, 0, (1 << 63) - 1]:
                add(f"boundary:{kind}:{side}:{time}", [kind, 65535, side, (1 << 64) - 1, 0, (1 << 64) - 1, 0, (1 << 32) - 1, time], bytes([255]) * 32, (1 << 32) - 1, (1 << 64) - 1)
    rng = random.Random(0x5E718)
    for index in range(512):
        values = [rng.randrange(6), rng.getrandbits(16), rng.randrange(2), rng.getrandbits(64), rng.getrandbits(64), rng.getrandbits(64), rng.getrandbits(64), rng.getrandbits(32), rng.randrange(-(1 << 63), 1 << 63)]
        add(f"deterministic:{index}", values, rng.randbytes(32), rng.randrange(1, 1 << 32), rng.getrandbits(64))
    payload = json.dumps(cases)
    def run(command):
        return json.loads(subprocess.check_output(command, input=payload, text=True, cwd=ROOT))
    rust = run(["cargo", "run", "--quiet", "--locked", "--example", "parity"])
    typescript = run(["node", "packages/typescript/test/parity.mjs"])
    assert len(rust) == len(typescript) == len(cases)
    for case, rust_case, ts_case in zip(cases, rust, typescript):
        assert rust_case == ts_case, f'{case["name"]}: cross-language mismatch'
        assert rust_case["order"] == case["expectedOrder"], f'{case["name"]}: independent order bytes mismatch'
        assert rust_case["message"] == case["expectedMessage"], f'{case["name"]}: independent signing bytes mismatch'
        assert rust_case["event"]["time"] == case["fields"]["clientTime"]
        assert rust_case["event"]["phase"] == int(case["fields"]["kind"])
    result = {"cases": len(cases), "source_orders": len(source), "boundaries": 48, "deterministic_cases": 512,
              "compared": ["order", "signing_message", "instruction_data", "account_order_and_flags", "PDA_addresses_and_bumps", "event_CPI_decoding"],
              "request_sha256": hashlib.sha256(payload.encode()).hexdigest(), "result": "pass"}
    print(json.dumps(result, indent=2))


if __name__ == "__main__":
    main()
