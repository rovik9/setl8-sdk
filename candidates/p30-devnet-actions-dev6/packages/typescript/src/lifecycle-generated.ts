import { PublicKey } from "@solana/web3.js";
export const lifecycleProtocol = {
  "types": {
    "TradingAccount": {
      "discriminator": [
        104,
        138,
        0,
        69,
        222,
        142,
        24,
        121
      ],
      "length": 207,
      "fields": [
        {
          "name": "trader",
          "tsName": "trader",
          "type": "pubkey",
          "offset": 8,
          "width": 32
        },
        {
          "name": "challenge_id",
          "tsName": "challengeId",
          "type": "u64",
          "offset": 40,
          "width": 8
        },
        {
          "name": "size_s",
          "tsName": "sizeS",
          "type": "u64",
          "offset": 48,
          "width": 8
        },
        {
          "name": "created_at",
          "tsName": "createdAt",
          "type": "i64",
          "offset": 56,
          "width": 8
        },
        {
          "name": "b",
          "tsName": "b",
          "type": "i64",
          "offset": 64,
          "width": 8
        },
        {
          "name": "q_tally",
          "tsName": "qTally",
          "type": "i64",
          "offset": 72,
          "width": 8
        },
        {
          "name": "lock_until",
          "tsName": "lockUntil",
          "type": "i64",
          "offset": 80,
          "width": 8
        },
        {
          "name": "last_batch_time",
          "tsName": "lastBatchTime",
          "type": "i64",
          "offset": 88,
          "width": 8
        },
        {
          "name": "last_activity_pushed",
          "tsName": "lastActivityPushed",
          "type": "i64",
          "offset": 96,
          "width": 8
        },
        {
          "name": "next_request_id",
          "tsName": "nextRequestId",
          "type": "u64",
          "offset": 104,
          "width": 8
        },
        {
          "name": "seq",
          "tsName": "seq",
          "type": "u64",
          "offset": 112,
          "width": 8
        },
        {
          "name": "journal_hash",
          "tsName": "journalHash",
          "type": {
            "array": [
              "u8",
              32
            ]
          },
          "offset": 120,
          "width": 32
        },
        {
          "name": "trades_closed",
          "tsName": "tradesClosed",
          "type": "u32",
          "offset": 152,
          "width": 4
        },
        {
          "name": "ruleset_version",
          "tsName": "rulesetVersion",
          "type": "u16",
          "offset": 156,
          "width": 2
        },
        {
          "name": "status",
          "tsName": "status",
          "type": "u8",
          "offset": 158,
          "width": 1
        },
        {
          "name": "phase",
          "tsName": "phase",
          "type": "u8",
          "offset": 159,
          "width": 1
        },
        {
          "name": "latch",
          "tsName": "latch",
          "type": "u8",
          "offset": 160,
          "width": 1
        },
        {
          "name": "flat",
          "tsName": "flat",
          "type": "u8",
          "offset": 161,
          "width": 1
        },
        {
          "name": "pass_pending",
          "tsName": "passPending",
          "type": "u8",
          "offset": 162,
          "width": 1
        },
        {
          "name": "vetoes",
          "tsName": "vetoes",
          "type": "u8",
          "offset": 163,
          "width": 1
        },
        {
          "name": "bump",
          "tsName": "bump",
          "type": "u8",
          "offset": 164,
          "width": 1
        },
        {
          "name": "tight_on",
          "tsName": "tightOn",
          "type": "u8",
          "offset": 165,
          "width": 1
        },
        {
          "name": "held",
          "tsName": "held",
          "type": "u8",
          "offset": 166,
          "width": 1
        },
        {
          "name": "r",
          "tsName": "r",
          "type": "i64",
          "offset": 167,
          "width": 8
        },
        {
          "name": "g_peak",
          "tsName": "gPeak",
          "type": "i64",
          "offset": 175,
          "width": 8
        },
        {
          "name": "l_level",
          "tsName": "lLevel",
          "type": "i64",
          "offset": 183,
          "width": 8
        },
        {
          "name": "pass_requested_at",
          "tsName": "passRequestedAt",
          "type": "i64",
          "offset": 191,
          "width": 8
        },
        {
          "name": "pass_proposed_at",
          "tsName": "passProposedAt",
          "type": "i64",
          "offset": 199,
          "width": 8
        }
      ]
    },
    "WalletProfile": {
      "discriminator": [
        9,
        216,
        26,
        246,
        37,
        66,
        29,
        169
      ],
      "length": 56,
      "fields": [
        {
          "name": "trader",
          "tsName": "trader",
          "type": "pubkey",
          "offset": 8,
          "width": 32
        },
        {
          "name": "next_challenge_id",
          "tsName": "nextChallengeId",
          "type": "u64",
          "offset": 40,
          "width": 8
        },
        {
          "name": "active_count",
          "tsName": "activeCount",
          "type": "u8",
          "offset": 48,
          "width": 1
        },
        {
          "name": "bump",
          "tsName": "bump",
          "type": "u8",
          "offset": 49,
          "width": 1
        },
        {
          "name": "banned",
          "tsName": "banned",
          "type": "u8",
          "offset": 50,
          "width": 1
        },
        {
          "name": "held_count",
          "tsName": "heldCount",
          "type": "u8",
          "offset": 51,
          "width": 1
        },
        {
          "name": "pad",
          "tsName": "pad",
          "type": {
            "array": [
              "u8",
              4
            ]
          },
          "offset": 52,
          "width": 4
        }
      ]
    },
    "PassRequested": {
      "discriminator": [
        206,
        130,
        251,
        227,
        33,
        49,
        9,
        167
      ],
      "length": 113,
      "fields": [
        {
          "name": "account",
          "tsName": "account",
          "type": "pubkey",
          "offset": 16,
          "width": 32
        },
        {
          "name": "phase",
          "tsName": "phase",
          "type": "u8",
          "offset": 48,
          "width": 1
        },
        {
          "name": "amount",
          "tsName": "amount",
          "type": "u64",
          "offset": 49,
          "width": 8
        },
        {
          "name": "b",
          "tsName": "b",
          "type": "i64",
          "offset": 57,
          "width": 8
        },
        {
          "name": "seq",
          "tsName": "seq",
          "type": "u64",
          "offset": 65,
          "width": 8
        },
        {
          "name": "journal_hash",
          "tsName": "journalHash",
          "type": {
            "array": [
              "u8",
              32
            ]
          },
          "offset": 73,
          "width": 32
        },
        {
          "name": "time",
          "tsName": "time",
          "type": "i64",
          "offset": 105,
          "width": 8
        }
      ]
    },
    "AccountAbandoned": {
      "discriminator": [
        214,
        162,
        207,
        60,
        170,
        185,
        219,
        141
      ],
      "length": 88,
      "fields": [
        {
          "name": "account",
          "tsName": "account",
          "type": "pubkey",
          "offset": 16,
          "width": 32
        },
        {
          "name": "trader",
          "tsName": "trader",
          "type": "pubkey",
          "offset": 48,
          "width": 32
        },
        {
          "name": "time",
          "tsName": "time",
          "type": "i64",
          "offset": 80,
          "width": 8
        }
      ]
    }
  },
  "instructions": {
    "request_advance": {
      "name": "request_advance",
      "discriminator": [
        30,
        94,
        222,
        131,
        223,
        83,
        0,
        28
      ],
      "accounts": [
        {
          "name": "trader",
          "docs": [
            "The owner of the account; no payer account is needed (nothing is created, no lamports move)."
          ],
          "signer": true
        },
        {
          "name": "trading_account",
          "writable": true,
          "pda": {
            "seeds": [
              {
                "kind": "const",
                "value": [
                  97,
                  99,
                  99,
                  116
                ]
              },
              {
                "kind": "account",
                "path": "trading_account.trader",
                "account": "TradingAccount"
              },
              {
                "kind": "account",
                "path": "trading_account.challenge_id",
                "account": "TradingAccount"
              }
            ]
          }
        },
        {
          "name": "wallet",
          "writable": true,
          "pda": {
            "seeds": [
              {
                "kind": "const",
                "value": [
                  119,
                  97,
                  108,
                  108,
                  101,
                  116
                ]
              },
              {
                "kind": "account",
                "path": "trading_account.trader",
                "account": "TradingAccount"
              }
            ]
          }
        },
        {
          "name": "config",
          "pda": {
            "seeds": [
              {
                "kind": "const",
                "value": [
                  99,
                  111,
                  110,
                  102,
                  105,
                  103
                ]
              }
            ]
          }
        },
        {
          "name": "sector_authority",
          "pda": {
            "seeds": [
              {
                "kind": "const",
                "value": [
                  115,
                  101,
                  116,
                  108,
                  56,
                  95,
                  115,
                  101,
                  99,
                  116,
                  111,
                  114,
                  95,
                  97,
                  117,
                  116,
                  104,
                  111,
                  114,
                  105,
                  116,
                  121
                ]
              }
            ]
          }
        },
        {
          "name": "vault_program"
        },
        {
          "name": "product_registry"
        },
        {
          "name": "vault_trader_state",
          "writable": true
        },
        {
          "name": "event_authority",
          "pda": {
            "seeds": [
              {
                "kind": "const",
                "value": [
                  95,
                  95,
                  101,
                  118,
                  101,
                  110,
                  116,
                  95,
                  97,
                  117,
                  116,
                  104,
                  111,
                  114,
                  105,
                  116,
                  121
                ]
              }
            ]
          }
        },
        {
          "name": "program"
        }
      ],
      "args": []
    },
    "release_account": {
      "name": "release_account",
      "discriminator": [
        137,
        165,
        86,
        11,
        198,
        211,
        78,
        15
      ],
      "accounts": [
        {
          "name": "trader",
          "signer": true
        },
        {
          "name": "trading_account",
          "writable": true,
          "pda": {
            "seeds": [
              {
                "kind": "const",
                "value": [
                  97,
                  99,
                  99,
                  116
                ]
              },
              {
                "kind": "account",
                "path": "trading_account.trader",
                "account": "TradingAccount"
              },
              {
                "kind": "account",
                "path": "trading_account.challenge_id",
                "account": "TradingAccount"
              }
            ]
          }
        },
        {
          "name": "wallet",
          "writable": true,
          "pda": {
            "seeds": [
              {
                "kind": "const",
                "value": [
                  119,
                  97,
                  108,
                  108,
                  101,
                  116
                ]
              },
              {
                "kind": "account",
                "path": "trading_account.trader",
                "account": "TradingAccount"
              }
            ]
          }
        },
        {
          "name": "config",
          "pda": {
            "seeds": [
              {
                "kind": "const",
                "value": [
                  99,
                  111,
                  110,
                  102,
                  105,
                  103
                ]
              }
            ]
          }
        },
        {
          "name": "sector_authority",
          "pda": {
            "seeds": [
              {
                "kind": "const",
                "value": [
                  115,
                  101,
                  116,
                  108,
                  56,
                  95,
                  115,
                  101,
                  99,
                  116,
                  111,
                  114,
                  95,
                  97,
                  117,
                  116,
                  104,
                  111,
                  114,
                  105,
                  116,
                  121
                ]
              }
            ]
          }
        },
        {
          "name": "vault_program"
        },
        {
          "name": "product_registry"
        },
        {
          "name": "vault_trader_state",
          "writable": true
        },
        {
          "name": "event_authority",
          "pda": {
            "seeds": [
              {
                "kind": "const",
                "value": [
                  95,
                  95,
                  101,
                  118,
                  101,
                  110,
                  116,
                  95,
                  97,
                  117,
                  116,
                  104,
                  111,
                  114,
                  105,
                  116,
                  121
                ]
              }
            ]
          }
        },
        {
          "name": "program"
        }
      ],
      "args": []
    },
    "close_account": {
      "name": "close_account",
      "discriminator": [
        125,
        255,
        149,
        14,
        110,
        34,
        72,
        24
      ],
      "accounts": [
        {
          "name": "trader",
          "writable": true,
          "signer": true
        },
        {
          "name": "trading_account",
          "writable": true,
          "pda": {
            "seeds": [
              {
                "kind": "const",
                "value": [
                  97,
                  99,
                  99,
                  116
                ]
              },
              {
                "kind": "account",
                "path": "trading_account.trader",
                "account": "TradingAccount"
              },
              {
                "kind": "account",
                "path": "trading_account.challenge_id",
                "account": "TradingAccount"
              }
            ]
          }
        }
      ],
      "args": []
    }
  },
  "releaseAccountCuLimit": 400000
} as const;
export interface TradingAccount {
  trader: PublicKey;
  challengeId: bigint;
  sizeS: bigint;
  createdAt: bigint;
  b: bigint;
  qTally: bigint;
  lockUntil: bigint;
  lastBatchTime: bigint;
  lastActivityPushed: bigint;
  nextRequestId: bigint;
  seq: bigint;
  journalHash: Uint8Array;
  tradesClosed: number;
  rulesetVersion: number;
  status: number;
  phase: number;
  latch: number;
  flat: number;
  passPending: number;
  vetoes: number;
  bump: number;
  tightOn: number;
  held: number;
  r: bigint;
  gPeak: bigint;
  lLevel: bigint;
  passRequestedAt: bigint;
  passProposedAt: bigint;
}
export function readTradingAccount(data: Uint8Array): TradingAccount {
  const view = new DataView(data.buffer, data.byteOffset, data.byteLength);
  return {
    trader: new PublicKey(data.subarray(8, 40)),
    challengeId: view.getBigUint64(40, true),
    sizeS: view.getBigUint64(48, true),
    createdAt: view.getBigInt64(56, true),
    b: view.getBigInt64(64, true),
    qTally: view.getBigInt64(72, true),
    lockUntil: view.getBigInt64(80, true),
    lastBatchTime: view.getBigInt64(88, true),
    lastActivityPushed: view.getBigInt64(96, true),
    nextRequestId: view.getBigUint64(104, true),
    seq: view.getBigUint64(112, true),
    journalHash: new Uint8Array(data.subarray(120, 152)),
    tradesClosed: view.getUint32(152, true),
    rulesetVersion: view.getUint16(156, true),
    status: view.getUint8(158),
    phase: view.getUint8(159),
    latch: view.getUint8(160),
    flat: view.getUint8(161),
    passPending: view.getUint8(162),
    vetoes: view.getUint8(163),
    bump: view.getUint8(164),
    tightOn: view.getUint8(165),
    held: view.getUint8(166),
    r: view.getBigInt64(167, true),
    gPeak: view.getBigInt64(175, true),
    lLevel: view.getBigInt64(183, true),
    passRequestedAt: view.getBigInt64(191, true),
    passProposedAt: view.getBigInt64(199, true),
  };
}
export interface WalletProfile {
  trader: PublicKey;
  nextChallengeId: bigint;
  activeCount: number;
  bump: number;
  banned: number;
  heldCount: number;
  pad: Uint8Array;
}
export function readWalletProfile(data: Uint8Array): WalletProfile {
  const view = new DataView(data.buffer, data.byteOffset, data.byteLength);
  return {
    trader: new PublicKey(data.subarray(8, 40)),
    nextChallengeId: view.getBigUint64(40, true),
    activeCount: view.getUint8(48),
    bump: view.getUint8(49),
    banned: view.getUint8(50),
    heldCount: view.getUint8(51),
    pad: new Uint8Array(data.subarray(52, 56)),
  };
}
export interface PassRequested {
  account: PublicKey;
  phase: number;
  amount: bigint;
  b: bigint;
  seq: bigint;
  journalHash: Uint8Array;
  time: bigint;
}
export function readPassRequested(data: Uint8Array): PassRequested {
  const view = new DataView(data.buffer, data.byteOffset, data.byteLength);
  return {
    account: new PublicKey(data.subarray(16, 48)),
    phase: view.getUint8(48),
    amount: view.getBigUint64(49, true),
    b: view.getBigInt64(57, true),
    seq: view.getBigUint64(65, true),
    journalHash: new Uint8Array(data.subarray(73, 105)),
    time: view.getBigInt64(105, true),
  };
}
export interface AccountAbandoned {
  account: PublicKey;
  trader: PublicKey;
  time: bigint;
}
export function readAccountAbandoned(data: Uint8Array): AccountAbandoned {
  const view = new DataView(data.buffer, data.byteOffset, data.byteLength);
  return {
    account: new PublicKey(data.subarray(16, 48)),
    trader: new PublicKey(data.subarray(48, 80)),
    time: view.getBigInt64(80, true),
  };
}
