import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { createPublicKey, verify } from "node:crypto";
import test from "node:test";
import { PublicKey } from "@solana/web3.js";
import * as sdk from "../dist/index.js";

const fixtures = JSON.parse(readFileSync(new URL("../../../fixtures/orders.json", import.meta.url)));
const idl = JSON.parse(readFileSync(new URL("../../../fixtures/upstream/lev/idl.json", import.meta.url)));
const bytes = text => Uint8Array.from(Buffer.from(text, "hex"));
const configInput = () => ({ interfaceId: sdk.protocol.interfaceId, cluster: "localnet", genesisHash: new Uint8Array(32).fill(7),
  levProgramId: new PublicKey(sdk.protocol.levProgramId), vaultProgramId: new PublicKey(sdk.protocol.vaultProgramId) });
const config = sdk.createDevelopmentConfig(configInput());
const order = () => ({ kind: sdk.IntentKind.Limit, market: 0x0102, side: 1, qty: 0x1112131415161718n,
  priceE12: 7n, slE12: 8n, tpE12: 9n, targetNonce: 0x0a0b0c0d, clientTime: -5n });

test("all 17 upstream signed orders round-trip and signatures bind the account, nonce and exact order bytes", () => {
  assert.equal(fixtures.cases.length, 17);
  for (const fixture of fixtures.cases) {
    const encoded = bytes(fixture.order);
    assert.deepEqual(sdk.encodeOrder(sdk.decodeOrder(encoded)), encoded);
    const message = sdk.signingMessage(bytes(fixture.account), Number(fixture.nonce), encoded);
    const key = createPublicKey({ format: "der", type: "spki", key: Buffer.concat([Buffer.from("302a300506032b6570032100", "hex"), Buffer.from(fixture.trader, "hex")]) });
    assert.equal(message.length, 93);
    assert(verify(null, message, key, Buffer.from(fixture.sig, "hex")), fixture.name);
    for (const offset of [7, 40, 45]) {
      const changed = message.slice();
      changed[offset] ^= 1;
      assert.equal(verify(null, changed, key, Buffer.from(fixture.sig, "hex")), false);
    }
  }
});

test("every intent kind, signed i64 boundary, u64 and u32 boundary round-trips", () => {
  for (let kind = 0; kind <= 5; kind++) {
    for (const side of [0, 1]) {
      for (const clientTime of [-(1n << 63n), -1n, 0n, (1n << 63n) - 1n]) {
        const value = { ...order(), kind, side, market: 65535, qty: (1n << 64n) - 1n, priceE12: (1n << 64n) - 1n, slE12: 0n, tpE12: (1n << 64n) - 1n, targetNonce: 4294967295, clientTime };
        assert.deepEqual(sdk.decodeOrder(sdk.encodeOrder(value)), value);
        assert.deepEqual(sdk.orderFromTransport(JSON.parse(JSON.stringify(sdk.orderToTransport(value)))), value);
      }
    }
  }
});

test("malformed encodings, every invalid kind and side and lengths are rejected", () => {
  const encoded = sdk.encodeOrder(order());
  for (let kind = 6; kind <= 255; kind++) {
    const bad = encoded.slice();
    bad[0] = kind;
    assert.throws(() => sdk.decodeOrder(bad));
    assert.throws(() => sdk.encodeOrder({ ...order(), kind }));
    assert.throws(() => sdk.signingMessage(new Uint8Array(32), 1, bad));
  }
  for (let side = 2; side <= 255; side++) {
    const bad = encoded.slice();
    bad[3] = side;
    assert.throws(() => sdk.decodeOrder(bad));
    assert.throws(() => sdk.encodeOrder({ ...order(), side }));
  }
  for (let length = 0; length < 48; length++) assert.throws(() => sdk.decodeOrder(encoded.subarray(0, length)));
  assert.throws(() => sdk.decodeOrder(new Uint8Array(49)));
  assert.throws(() => sdk.signingMessage(new Uint8Array(31), 1, encoded));
  assert.throws(() => sdk.signingMessage(new Uint8Array(32), 0, encoded));
});

test("numbers cannot wrap, round, overflow, substitute for bigint, or enter through lossy JSON", () => {
  for (const field of ["qty", "priceE12", "slE12", "tpE12"]) {
    for (const value of [-1n, 1n << 64n, 9007199254740992, "7", NaN]) {
      assert.throws(() => sdk.encodeOrder({ ...order(), [field]: value }));
    }
  }
  for (const value of [-(1n << 63n) - 1n, 1n << 63n, -5, "-5"]) assert.throws(() => sdk.encodeOrder({ ...order(), clientTime: value }));
  for (const field of ["kind", "market", "side", "targetNonce"]) {
    for (const value of [-1, 0.5, Infinity, NaN, Number.MAX_SAFE_INTEGER + 1, 1n, "1"]) {
      assert.throws(() => sdk.encodeOrder({ ...order(), [field]: value }));
    }
  }
  for (const nonce of [-1, 4294967296, 1.5, NaN, 1n]) assert.throws(() => sdk.signingMessage(new Uint8Array(32), nonce, sdk.encodeOrder(order())));
  for (const text of ["01", "+1", "-0", "1e3", " 1", "1.0", 9007199254740992]) {
    assert.throws(() => sdk.orderFromTransport({ ...sdk.orderToTransport(order()), qty: text }));
  }
});

test("nonzero byte offsets are decoded correctly and source buffers are not mutated", () => {
  const encoded = sdk.encodeOrder(order());
  const padded = new Uint8Array(64);
  padded.set(encoded, 7);
  assert.deepEqual(sdk.decodeOrder(padded.subarray(7, 55)), order());
  sdk.signingMessage(new Uint8Array(32).fill(9), 7, encoded);
  assert.deepEqual(encoded, sdk.encodeOrder(order()));
});

test("cancel_pass uses exactly the source-checked IDL order, privileges, discriminator and PDA seeds", () => {
  const trader = new PublicKey(new Uint8Array(32).fill(9));
  const instruction = sdk.buildCancelPass(config, trader, (1n << 64n) - 1n);
  const definition = idl.instructions.find(value => value.name === "cancel_pass");
  assert.deepEqual([...instruction.data], definition.discriminator);
  assert.deepEqual(instruction.keys.map(meta => [meta.isSigner, meta.isWritable]), definition.accounts.map(meta => [meta.signer ?? false, meta.writable ?? false]));
  const challenge = Buffer.alloc(8, 255);
  const account = PublicKey.findProgramAddressSync([Buffer.from("acct"), trader.toBuffer(), challenge], config.levProgramId);
  const event = PublicKey.findProgramAddressSync([Buffer.from("__event_authority")], config.levProgramId);
  assert.deepEqual(instruction.keys.map(meta => meta.pubkey.toBase58()), [trader, account[0], event[0], config.levProgramId].map(key => key.toBase58()));
  for (const value of [-1n, 1n << 64n, 0, "0"]) assert.throws(() => sdk.buildCancelPass(config, trader, value));
});

function eventBytes(time) {
  const data = new Uint8Array(57);
  data.set(sdk.protocol.eventCpiTag);
  data.set(sdk.protocol.passCancelledDiscriminator, 8);
  data.set(new Uint8Array(32).fill(8), 16);
  data[48] = 5;
  new DataView(data.buffer).setBigInt64(49, time, true);
  return data;
}

test("inner-instruction event decoding checks program, CPI prefix, event discriminator and complete length", () => {
  for (const time of [-(1n << 63n), -1n, 0n, (1n << 63n) - 1n]) {
    const data = eventBytes(time);
    assert.deepEqual(sdk.decodePassCancelledCpi(config, config.levProgramId, data), { account: new PublicKey(new Uint8Array(32).fill(8)), phase: 5, time });
    const padded = new Uint8Array(64);
    padded.set(data, 3);
    assert.equal(sdk.decodePassCancelledCpi(config, config.levProgramId, padded.subarray(3, 60)).time, time);
    for (let length = 0; length < 57; length++) assert.throws(() => sdk.decodePassCancelledCpi(config, config.levProgramId, data.subarray(0, length)));
    assert.throws(() => sdk.decodePassCancelledCpi(config, config.levProgramId, new Uint8Array([...data, 0])));
    assert.throws(() => sdk.decodePassCancelledCpi(config, config.vaultProgramId, data));
    assert.throws(() => sdk.decodePassCancelledCpi(config, config.levProgramId, data.subarray(8)));
    for (let offset = 0; offset < 16; offset++) {
      const changed = data.slice();
      changed[offset] ^= 1;
      assert.throws(() => sdk.decodePassCancelledCpi(config, config.levProgramId, changed));
    }
  }
});

test("configuration fails closed on unsupported interfaces, deployments and absent cluster identity", () => {
  for (const cluster of ["", "devnet", "mainnet-beta"]) assert.throws(() => sdk.createDevelopmentConfig({ ...configInput(), cluster }));
  assert.throws(() => sdk.createDevelopmentConfig({ ...configInput(), interfaceId: "v2" }));
  assert.throws(() => sdk.createDevelopmentConfig({ ...configInput(), genesisHash: new Uint8Array(32) }));
  assert.throws(() => sdk.createDevelopmentConfig({ ...configInput(), levProgramId: config.vaultProgramId }));
  const altered = { ...config, interfaceId: "v2" };
  assert.throws(() => sdk.buildCancelPass(altered, config.levProgramId, 0n));
  assert.throws(() => sdk.decodePassCancelledCpi(altered, config.levProgramId, eventBytes(0n)));
});
