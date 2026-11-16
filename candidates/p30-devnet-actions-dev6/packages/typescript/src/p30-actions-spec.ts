// Fixed source-checked action surface; never accepts arbitrary IDs.
export const expectedActionsDescriptor = Object.freeze({
  "schemaVersion": "1",
  "profileId": "p30-devnet-actions-2026-11-02-v1",
  "baseProfileId": "p30-devnet-2026-10-31-v1",
  "baseDescriptorSha256": "077ff530b2e8b48e676622dd1d5b1369e9c99d5c3ddcd8e5e7edd315783bd6b6",
  "configuredEvaluator": "9kSc8VXbUgRKwxcVaqBPnraZzE5eLT2cGP8bcqy7Kpb7",
  "scope": "one-account-unsigned-actions-and-history",
  "historyHandoffSha256": "d6272ac2e7f84fcdb904490bf1c9935de117313f0771a56ceee86365363651fd",
  "historyDemoSha256": "ee08e885c2f8a92d1f03d80e9648c3b880413d3160f3e6972086ad6ae8a4c663",
  "sdkLiveVerificationPerformed": "false",
  "runtimeImported": "false"
} as const);
export const actionSpecs = {
  "begin_heartbeat": {
    "accounts": [
      [
        "caller",
        true,
        false
      ],
      [
        "vault_state",
        false,
        true
      ],
      [
        "usdc_pool",
        false,
        false
      ],
      [
        "usdt_pool",
        false,
        false
      ]
    ],
    "args": [],
    "discriminator": [
      38,
      124,
      157,
      86,
      152,
      121,
      160,
      149
    ],
    "program": "vault"
  },
  "cancel_pass": {
    "accounts": [
      [
        "trader",
        true,
        false
      ],
      [
        "trading_account",
        false,
        true
      ],
      [
        "event_authority",
        false,
        false
      ],
      [
        "program",
        false,
        false
      ]
    ],
    "args": [],
    "discriminator": [
      136,
      162,
      112,
      3,
      11,
      224,
      120,
      151
    ],
    "program": "lev"
  },
  "confirm_pass": {
    "accounts": [
      [
        "evaluator",
        true,
        false
      ],
      [
        "trading_account",
        false,
        true
      ],
      [
        "config",
        false,
        false
      ],
      [
        "event_authority",
        false,
        false
      ],
      [
        "program",
        false,
        false
      ]
    ],
    "args": [],
    "discriminator": [
      164,
      43,
      219,
      233,
      11,
      117,
      244,
      186
    ],
    "program": "lev"
  },
  "finalize_heartbeat": {
    "accounts": [
      [
        "caller",
        true,
        false
      ],
      [
        "vault_state",
        false,
        true
      ],
      [
        "usdc_pool",
        false,
        false
      ],
      [
        "usdt_pool",
        false,
        false
      ]
    ],
    "args": [],
    "discriminator": [
      53,
      156,
      100,
      192,
      145,
      238,
      80,
      255
    ],
    "program": "vault"
  },
  "finalize_pass": {
    "accounts": [
      [
        "payer",
        true,
        true
      ],
      [
        "trading_account",
        false,
        true
      ],
      [
        "config",
        false,
        true
      ],
      [
        "payout_tally",
        false,
        true
      ],
      [
        "wallet",
        false,
        true
      ],
      [
        "sector_authority",
        false,
        false
      ],
      [
        "vault_program",
        false,
        false
      ],
      [
        "product_registry",
        false,
        true
      ],
      [
        "vault_trader_state",
        false,
        true
      ],
      [
        "vault_state",
        false,
        true
      ],
      [
        "payout_claim",
        false,
        true
      ],
      [
        "system_program",
        false,
        false
      ],
      [
        "event_authority",
        false,
        false
      ],
      [
        "program",
        false,
        false
      ]
    ],
    "args": [],
    "discriminator": [
      76,
      227,
      158,
      191,
      22,
      76,
      245,
      13
    ],
    "program": "lev"
  },
  "post_journal": {
    "accounts": [
      [
        "evaluator",
        true,
        true
      ],
      [
        "trading_account",
        false,
        true
      ],
      [
        "config",
        false,
        false
      ],
      [
        "ruleset",
        false,
        false
      ],
      [
        "event_authority",
        false,
        false
      ],
      [
        "program",
        false,
        false
      ]
    ],
    "args": [
      {
        "name": "batch_bytes",
        "type": "bytes"
      }
    ],
    "discriminator": [
      214,
      182,
      154,
      11,
      239,
      55,
      174,
      181
    ],
    "program": "lev"
  },
  "reconcile_product": {
    "accounts": [
      [
        "caller",
        true,
        false
      ],
      [
        "product_registry",
        false,
        true
      ],
      [
        "payout_tally",
        false,
        false
      ]
    ],
    "args": [
      {
        "name": "product_program_id",
        "type": "pubkey"
      }
    ],
    "discriminator": [
      196,
      97,
      47,
      23,
      32,
      65,
      106,
      50
    ],
    "program": "vault"
  },
  "reject_pass": {
    "accounts": [
      [
        "evaluator",
        true,
        false
      ],
      [
        "trading_account",
        false,
        true
      ],
      [
        "config",
        false,
        false
      ],
      [
        "event_authority",
        false,
        false
      ],
      [
        "program",
        false,
        false
      ]
    ],
    "args": [
      {
        "name": "reason",
        "type": "u8"
      }
    ],
    "discriminator": [
      167,
      170,
      34,
      88,
      231,
      141,
      219,
      228
    ],
    "program": "lev"
  },
  "release_account": {
    "accounts": [
      [
        "trader",
        true,
        false
      ],
      [
        "trading_account",
        false,
        true
      ],
      [
        "wallet",
        false,
        true
      ],
      [
        "config",
        false,
        false
      ],
      [
        "sector_authority",
        false,
        false
      ],
      [
        "vault_program",
        false,
        false
      ],
      [
        "product_registry",
        false,
        false
      ],
      [
        "vault_trader_state",
        false,
        true
      ],
      [
        "event_authority",
        false,
        false
      ],
      [
        "program",
        false,
        false
      ]
    ],
    "args": [],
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
    "program": "lev"
  },
  "report_fail": {
    "accounts": [
      [
        "evaluator",
        true,
        true
      ],
      [
        "trading_account",
        false,
        true
      ],
      [
        "config",
        false,
        false
      ],
      [
        "ruleset",
        false,
        false
      ],
      [
        "wallet",
        false,
        true
      ],
      [
        "sector_authority",
        false,
        false
      ],
      [
        "vault_program",
        false,
        false
      ],
      [
        "product_registry",
        false,
        false
      ],
      [
        "vault_trader_state",
        false,
        true
      ],
      [
        "event_authority",
        false,
        false
      ],
      [
        "program",
        false,
        false
      ]
    ],
    "args": [
      {
        "name": "batch_bytes",
        "type": "bytes"
      },
      {
        "name": "reason",
        "type": "u8"
      }
    ],
    "discriminator": [
      191,
      77,
      20,
      219,
      252,
      197,
      100,
      149
    ],
    "program": "lev"
  },
  "request_advance": {
    "accounts": [
      [
        "trader",
        true,
        false
      ],
      [
        "trading_account",
        false,
        true
      ],
      [
        "wallet",
        false,
        true
      ],
      [
        "config",
        false,
        false
      ],
      [
        "sector_authority",
        false,
        false
      ],
      [
        "vault_program",
        false,
        false
      ],
      [
        "product_registry",
        false,
        false
      ],
      [
        "vault_trader_state",
        false,
        true
      ],
      [
        "event_authority",
        false,
        false
      ],
      [
        "program",
        false,
        false
      ]
    ],
    "args": [],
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
    "program": "lev"
  },
  "settle_claims": {
    "accounts": [
      [
        "caller",
        true,
        true
      ],
      [
        "vault_state",
        false,
        true
      ],
      [
        "usdc_mint",
        false,
        false
      ],
      [
        "usdt_mint",
        false,
        false
      ],
      [
        "usdc_pool",
        false,
        true
      ],
      [
        "usdt_pool",
        false,
        true
      ],
      [
        "token_program",
        false,
        false
      ]
    ],
    "args": [],
    "discriminator": [
      58,
      91,
      9,
      15,
      201,
      59,
      179,
      94
    ],
    "program": "vault"
  },
  "touch_activity": {
    "accounts": [
      [
        "evaluator",
        true,
        false
      ],
      [
        "trading_account",
        false,
        true
      ],
      [
        "wallet",
        false,
        true
      ],
      [
        "config",
        false,
        false
      ],
      [
        "sector_authority",
        false,
        false
      ],
      [
        "vault_program",
        false,
        false
      ],
      [
        "product_registry",
        false,
        false
      ],
      [
        "vault_trader_state",
        false,
        true
      ],
      [
        "event_authority",
        false,
        false
      ],
      [
        "program",
        false,
        false
      ]
    ],
    "args": [],
    "discriminator": [
      51,
      242,
      242,
      164,
      4,
      213,
      246,
      52
    ],
    "program": "lev"
  }
} as const;
