export class Writer {
  private parts: Uint8Array[] = [];
  fixed(data: Uint8Array, length: number): void {
    if (!(data instanceof Uint8Array) || data.length !== length) throw new RangeError(`Expected ${length} bytes`);
    this.parts.push(new Uint8Array(data));
  }
  private integer(value: number | bigint, width: number, signed: boolean): void {
    if (width <= 4) {
      if (typeof value !== "number" || !Number.isSafeInteger(value)) throw new RangeError("Expected exact small integer");
    } else if (typeof value !== "bigint") throw new RangeError("Expected bigint");
    const bits = BigInt(width * 8);
    const integer = BigInt(value);
    const minimum = signed ? -(1n << (bits - 1n)) : 0n;
    const maximum = (1n << (bits - (signed ? 1n : 0n))) - 1n;
    if (integer < minimum || integer > maximum) throw new RangeError("Integer outside wire range");
    let encoded = BigInt.asUintN(width * 8, integer);
    const data = new Uint8Array(width);
    for (let index = 0; index < width; index++) { data[index] = Number(encoded & 255n); encoded >>= 8n; }
    this.parts.push(data);
  }
  u8(value: number): void { this.integer(value, 1, false); }
  u16(value: number): void { this.integer(value, 2, false); }
  u32(value: number): void { this.integer(value, 4, false); }
  u64(value: bigint): void { this.integer(value, 8, false); }
  i64(value: bigint): void { this.integer(value, 8, true); }
  i128(value: bigint): void { this.integer(value, 16, true); }
  bool(value: boolean): void {
    if (typeof value !== "boolean") throw new RangeError("Expected boolean");
    this.u8(value ? 1 : 0);
  }
  finish(): Uint8Array {
    const data = new Uint8Array(this.parts.reduce((size, part) => size + part.length, 0));
    let offset = 0;
    for (const part of this.parts) { data.set(part, offset); offset += part.length; }
    return data;
  }
}
