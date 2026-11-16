export const journalInstructions = {
  "post_journal": {
    "name": "post_journal",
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
    "accounts": [
      {
        "name": "evaluator",
        "docs": [
          "The evaluator key (also the fee payer)."
        ],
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
        "name": "ruleset",
        "docs": [
          "The rule set the account was bought under (its `spread_e6` gives the half-spread of each market)."
        ],
        "pda": {
          "seeds": [
            {
              "kind": "const",
              "value": [
                114,
                117,
                108,
                101,
                115,
                101,
                116
              ]
            },
            {
              "kind": "account",
              "path": "trading_account.ruleset_version",
              "account": "TradingAccount"
            }
          ]
        }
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
    "args": [
      {
        "name": "batch_bytes",
        "type": "bytes"
      }
    ]
  },
  "report_fail": {
    "name": "report_fail",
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
    "accounts": [
      {
        "name": "evaluator",
        "docs": [
          "The evaluator key (also the fee payer)."
        ],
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
        "name": "ruleset",
        "docs": [
          "The rule set the account was bought under (spreads)."
        ],
        "pda": {
          "seeds": [
            {
              "kind": "const",
              "value": [
                114,
                117,
                108,
                101,
                115,
                101,
                116
              ]
            },
            {
              "kind": "account",
              "path": "trading_account.ruleset_version",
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
    "args": [
      {
        "name": "batch_bytes",
        "type": "bytes"
      },
      {
        "name": "reason",
        "type": "u8"
      }
    ]
  }
} as const;
