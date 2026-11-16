import { Reader, DecodeError } from "./wire.js";
import { Writer } from "./journal-wire.js";
export type JournalSide = 0 | 1;
export type JournalOrderKind = 0 | 1 | 2;
export type JournalCloseReason = 0 | 1 | 2 | 3 | 4 | 5;
export type JournalFeeKind = 0 | 1;
export type JournalFailReason = 0 | 1;
export type JournalEvent =
| { type: "Fill"; market: number; side: JournalSide; orderKind: JournalOrderKind; qty: bigint; priceE12: bigint; time: bigint; avgEntryAfter: bigint; margin: bigint; sl: bigint; tp: bigint; intentId: number; proof: number }
| { type: "Close"; market: number; side: JournalSide; qty: bigint; entryE12: bigint; exitE12: bigint; time: bigint; timerStart: bigint; pnl: bigint; quick: boolean; credited: bigint; reason: JournalCloseReason; intentId: number; proof: number }
| { type: "Fee"; kind: JournalFeeKind; market: number; amount: bigint; time: bigint }
| { type: "TightStart"; time: bigint; pOpen: bigint; r: bigint; lStart: bigint; gPeak: bigint; lLevel: bigint; proof: number }
| { type: "FloorRaised"; time: bigint; gPeak: bigint; lLevel: bigint; proof: number }
| { type: "TightEnd"; time: bigint }
| { type: "Breach"; time: bigint; lLevel: bigint; bAfter: bigint; proof: number }
| { type: "Fail"; time: bigint; reason: JournalFailReason; bAfter: bigint; proof: number }
| { type: "Meta"; time: bigint; flat: boolean; samplesHash: Uint8Array; intentsHash: Uint8Array; engineVersion: number }
;
export function readJournalEvent(reader: Reader): JournalEvent { switch (reader.u8()) {
case 0: return { type: "Fill",
market: reader.u16(),
side: readEnum(reader, 2) as JournalSide,
orderKind: readEnum(reader, 3) as JournalOrderKind,
qty: reader.u64(),
priceE12: reader.u64(),
time: reader.i64(),
avgEntryAfter: reader.u64(),
margin: reader.u64(),
sl: reader.u64(),
tp: reader.u64(),
intentId: reader.u32(),
proof: reader.u8(),
};
case 1: return { type: "Close",
market: reader.u16(),
side: readEnum(reader, 2) as JournalSide,
qty: reader.u64(),
entryE12: reader.u64(),
exitE12: reader.u64(),
time: reader.i64(),
timerStart: reader.i64(),
pnl: reader.i64(),
quick: reader.bool(),
credited: reader.i64(),
reason: readEnum(reader, 6) as JournalCloseReason,
intentId: reader.u32(),
proof: reader.u8(),
};
case 2: return { type: "Fee",
kind: readEnum(reader, 2) as JournalFeeKind,
market: reader.u16(),
amount: reader.u64(),
time: reader.i64(),
};
case 3: return { type: "TightStart",
time: reader.i64(),
pOpen: reader.i64(),
r: reader.i64(),
lStart: reader.i64(),
gPeak: reader.i64(),
lLevel: reader.i64(),
proof: reader.u8(),
};
case 4: return { type: "FloorRaised",
time: reader.i64(),
gPeak: reader.i64(),
lLevel: reader.i64(),
proof: reader.u8(),
};
case 5: return { type: "TightEnd",
time: reader.i64(),
};
case 6: return { type: "Breach",
time: reader.i64(),
lLevel: reader.i64(),
bAfter: reader.i64(),
proof: reader.u8(),
};
case 7: return { type: "Fail",
time: reader.i64(),
reason: readEnum(reader, 2) as JournalFailReason,
bAfter: reader.i64(),
proof: reader.u8(),
};
case 8: return { type: "Meta",
time: reader.i64(),
flat: reader.bool(),
samplesHash: reader.take(32),
intentsHash: reader.take(32),
engineVersion: reader.u16(),
};
default: throw new DecodeError("InvalidValue"); } }
function readEnum(reader: Reader, count: number): number { const value = reader.u8(); if (value >= count) throw new DecodeError("InvalidValue"); return value; }
export function writeJournalEvent(writer: Writer, value: JournalEvent): void { switch (value.type) {
case "Fill": writer.u8(0);
writer.u16(value.market);
if (!Number.isSafeInteger(value.side) || value.side < 0 || value.side >= 2) throw new RangeError("Invalid Side"); writer.u8(value.side);
if (!Number.isSafeInteger(value.orderKind) || value.orderKind < 0 || value.orderKind >= 3) throw new RangeError("Invalid OrderKind"); writer.u8(value.orderKind);
writer.u64(value.qty);
writer.u64(value.priceE12);
writer.i64(value.time);
writer.u64(value.avgEntryAfter);
writer.u64(value.margin);
writer.u64(value.sl);
writer.u64(value.tp);
writer.u32(value.intentId);
writer.u8(value.proof);
break;
case "Close": writer.u8(1);
writer.u16(value.market);
if (!Number.isSafeInteger(value.side) || value.side < 0 || value.side >= 2) throw new RangeError("Invalid Side"); writer.u8(value.side);
writer.u64(value.qty);
writer.u64(value.entryE12);
writer.u64(value.exitE12);
writer.i64(value.time);
writer.i64(value.timerStart);
writer.i64(value.pnl);
writer.bool(value.quick);
writer.i64(value.credited);
if (!Number.isSafeInteger(value.reason) || value.reason < 0 || value.reason >= 6) throw new RangeError("Invalid CloseReason"); writer.u8(value.reason);
writer.u32(value.intentId);
writer.u8(value.proof);
break;
case "Fee": writer.u8(2);
if (!Number.isSafeInteger(value.kind) || value.kind < 0 || value.kind >= 2) throw new RangeError("Invalid FeeKind"); writer.u8(value.kind);
writer.u16(value.market);
writer.u64(value.amount);
writer.i64(value.time);
break;
case "TightStart": writer.u8(3);
writer.i64(value.time);
writer.i64(value.pOpen);
writer.i64(value.r);
writer.i64(value.lStart);
writer.i64(value.gPeak);
writer.i64(value.lLevel);
writer.u8(value.proof);
break;
case "FloorRaised": writer.u8(4);
writer.i64(value.time);
writer.i64(value.gPeak);
writer.i64(value.lLevel);
writer.u8(value.proof);
break;
case "TightEnd": writer.u8(5);
writer.i64(value.time);
break;
case "Breach": writer.u8(6);
writer.i64(value.time);
writer.i64(value.lLevel);
writer.i64(value.bAfter);
writer.u8(value.proof);
break;
case "Fail": writer.u8(7);
writer.i64(value.time);
if (!Number.isSafeInteger(value.reason) || value.reason < 0 || value.reason >= 2) throw new RangeError("Invalid FailReason"); writer.u8(value.reason);
writer.i64(value.bAfter);
writer.u8(value.proof);
break;
case "Meta": writer.u8(8);
writer.i64(value.time);
writer.bool(value.flat);
writer.fixed(value.samplesHash, 32);
writer.fixed(value.intentsHash, 32);
writer.u16(value.engineVersion);
break;
default: throw new RangeError("Unknown journal event"); } }
