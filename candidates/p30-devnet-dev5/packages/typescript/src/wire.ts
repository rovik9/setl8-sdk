import { PublicKey } from "@solana/web3.js";

export type DecodeErrorCode = "InvalidLength" | "InvalidDiscriminator" | "WrongOwner" | "InvalidAddress" | "InvalidBump" | "InvalidValue";

export class DecodeError extends Error {
  constructor(readonly code: DecodeErrorCode) {
    super(`Invalid protocol data: ${code}`);
    this.name = "DecodeError";
  }
}

export class Reader {
  private offset = 0;
  private readonly view: DataView;
  constructor(private readonly data: Uint8Array) {
    if (!(data instanceof Uint8Array)) throw new DecodeError("InvalidLength");
    this.view = new DataView(data.buffer, data.byteOffset, data.byteLength);
  }
  take(count: number): Uint8Array {
    if (!Number.isSafeInteger(count) || count < 0 || count > this.data.length - this.offset) throw new DecodeError("InvalidLength");
    const value = new Uint8Array(this.data.subarray(this.offset, this.offset + count));
    this.offset += count;
    return value;
  }
  private read<Value>(count: number, read: (offset: number) => Value): Value {
    if (count > this.data.length - this.offset) throw new DecodeError("InvalidLength");
    const value = read(this.offset);
    this.offset += count;
    return value;
  }
  u8(): number { return this.read(1, offset => this.view.getUint8(offset)); }
  u16(): number { return this.read(2, offset => this.view.getUint16(offset, true)); }
  u32(): number { return this.read(4, offset => this.view.getUint32(offset, true)); }
  u64(): bigint { return this.read(8, offset => this.view.getBigUint64(offset, true)); }
  i64(): bigint { return this.read(8, offset => this.view.getBigInt64(offset, true)); }
  pubkey(): PublicKey { return new PublicKey(this.take(32)); }
  bool(): boolean {
    const value = this.u8();
    if (value > 1) throw new DecodeError("InvalidValue");
    return value === 1;
  }
  bytes(): Uint8Array { return this.take(this.u32()); }
  matches(bytes: readonly number[]): boolean { return this.take(bytes.length).every((value, index) => value === bytes[index]); }
  finish(): void { if (this.offset !== this.data.length) throw new DecodeError("InvalidLength"); }
}
