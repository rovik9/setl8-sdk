// Field normalization for independent synthetic expectations, not protocol encoding.
use serde_json::{json, Value};
pub fn trading_account(value: &setl8_sdk::lifecycle_generated::TradingAccount) -> Value {
    json!({"trader": value.trader.to_string(),"challengeId": value.challenge_id.to_string(),"sizeS": value.size_s.to_string(),"createdAt": value.created_at.to_string(),"b": value.b.to_string(),"qTally": value.q_tally.to_string(),"lockUntil": value.lock_until.to_string(),"lastBatchTime": value.last_batch_time.to_string(),"lastActivityPushed": value.last_activity_pushed.to_string(),"nextRequestId": value.next_request_id.to_string(),"seq": value.seq.to_string(),"journalHash": value.journal_hash.iter().map(|item| item.to_string()).collect::<Vec<_>>(),"tradesClosed": value.trades_closed.to_string(),"rulesetVersion": value.ruleset_version.to_string(),"status": value.status.to_string(),"phase": value.phase.to_string(),"latch": value.latch.to_string(),"flat": value.flat.to_string(),"passPending": value.pass_pending.to_string(),"vetoes": value.vetoes.to_string(),"bump": value.bump.to_string(),"tightOn": value.tight_on.to_string(),"held": value.held.to_string(),"r": value.r.to_string(),"gPeak": value.g_peak.to_string(),"lLevel": value.l_level.to_string(),"passRequestedAt": value.pass_requested_at.to_string(),"passProposedAt": value.pass_proposed_at.to_string()})
}
pub fn wallet_profile(value: &setl8_sdk::lifecycle_generated::WalletProfile) -> Value {
    json!({"trader": value.trader.to_string(),"nextChallengeId": value.next_challenge_id.to_string(),"activeCount": value.active_count.to_string(),"bump": value.bump.to_string(),"banned": value.banned.to_string(),"heldCount": value.held_count.to_string(),"pad": value.pad.iter().map(|item| item.to_string()).collect::<Vec<_>>()})
}
pub fn sector_config(value: &setl8_sdk::extended_generated::SectorConfig) -> Value {
    json!({"adminA": value.admin_a.to_string(),"adminB": value.admin_b.to_string(),"evaluator": value.evaluator.to_string(),"vaultProgram": value.vault_program.to_string(),"sl8Wallet": value.sl8_wallet.to_string(),"currentRuleset": value.current_ruleset.to_string(),"marketCount": value.market_count.to_string(),"paused": value.paused.to_string(),"bump": value.bump.to_string(),"passDelaySecs": value.pass_delay_secs.to_string(),"maxPayoutPerWindow": value.max_payout_per_window.to_string(),"windowSecs": value.window_secs.to_string(),"windowStart": value.window_start.to_string(),"windowTotal": value.window_total.to_string(),"reserved": value.reserved.iter().map(|item| item.to_string()).collect::<Vec<_>>()})
}
pub fn rule_set(value: &setl8_sdk::extended_generated::RuleSet) -> Value {
    json!({"version": value.version.to_string(),"feeBps": value.fee_bps.to_string(),"tierCount": value.tier_count.to_string(),"ladderLen": value.ladder_len.to_string(),"leverageX": value.leverage_x.iter().map(|item| item.to_string()).collect::<Vec<_>>(),"holdingFeeE6": value.holding_fee_e6.iter().map(|item| item.to_string()).collect::<Vec<_>>(),"commissionE6": value.commission_e6.iter().map(|item| item.to_string()).collect::<Vec<_>>(),"tierSize": value.tier_size.iter().map(|item| item.to_string()).collect::<Vec<_>>(),"tierCost": value.tier_cost.iter().map(|item| item.to_string()).collect::<Vec<_>>(),"resetLadderBps": value.reset_ladder_bps.iter().map(|item| item.to_string()).collect::<Vec<_>>(),"spreadE6": value.spread_e6.iter().map(|item| item.to_string()).collect::<Vec<_>>(),"bump": value.bump.to_string(),"reserved": value.reserved.iter().map(|item| item.to_string()).collect::<Vec<_>>()})
}
pub fn opened(value: &setl8_sdk::extended_generated::Opened) -> Value {
    json!({"account": value.account.to_string(),"trader": value.trader.to_string(),"challengeId": value.challenge_id.to_string(),"sizeS": value.size_s.to_string(),"tierIndex": value.tier_index.to_string(),"phase": value.phase.to_string(),"rulesetVersion": value.ruleset_version.to_string(),"genesisHash": value.genesis_hash.iter().map(|item| item.to_string()).collect::<Vec<_>>(),"time": value.time.to_string()})
}
pub fn product_registry(value: &setl8_sdk::bindings_vault::ProductRegistry) -> Value {
    json!({"productProgramId": value.product_program_id.to_string(),"challengeSizes": value.challenge_sizes.iter().map(challenge_size).collect::<Vec<_>>(),"feeSplitBps": value.fee_split_bps.to_string(),"maxPayoutCount": value.max_payout_count.to_string(),"active": value.active,"totalRequestsEmitted": value.total_requests_emitted.to_string(),"resetPriceBps": value.reset_price_bps.iter().map(|item| item.to_string()).collect::<Vec<_>>(),"pauseReason": value.pause_reason.to_string(),"pausedSince": value.paused_since.to_string(),"totalPausedSecs": value.total_paused_secs.to_string(),"totalRequestedAmount": value.total_requested_amount.to_string(),"bump": value.bump.to_string()})
}
pub fn trader_state(value: &setl8_sdk::bindings_vault::TraderState) -> Value {
    json!({"traderWallet": value.trader_wallet.to_string(),"productProgramId": value.product_program_id.to_string(),"challengeId": value.challenge_id.to_string(),"accountSize": value.account_size.to_string(),"payoutCount": value.payout_count.to_string(),"status": format!("{:?}", value.status),"lastActivityTimestamp": value.last_activity_timestamp.to_string(),"pausedSecsSnapshot": value.paused_secs_snapshot.to_string(),"resetUsed": value.reset_used,"bump": value.bump.to_string()})
}
pub fn vault_state(value: &setl8_sdk::bindings_vault::VaultState) -> Value {
    json!({"usdcMint": value.usdc_mint.to_string(),"usdtMint": value.usdt_mint.to_string(),"usdcPool": value.usdc_pool.to_string(),"usdtPool": value.usdt_pool.to_string(),"sl8Wallet": value.sl8_wallet.to_string(),"usdcFloor": value.usdc_floor.to_string(),"usdtFloor": value.usdt_floor.to_string(),"floorUpdatedAt": value.floor_updated_at.to_string(),"openClaimsCount": value.open_claims_count.to_string(),"openClaimsTotal": value.open_claims_total.to_string(),"marketingWithdrawnUsdc": value.marketing_withdrawn_usdc.to_string(),"marketingWithdrawnUsdt": value.marketing_withdrawn_usdt.to_string(),"bondPrincipalOpenTotal": value.bond_principal_open_total.to_string(),"bondWithdrawalFeesRetained": value.bond_withdrawal_fees_retained.to_string(),"cycleId": value.cycle_id.to_string(),"cycleStartedAt": value.cycle_started_at.to_string(),"cycleActive": value.cycle_active,"cycleOwedSnapshot": value.cycle_owed_snapshot.to_string(),"cycleAvailableSnapshot": value.cycle_available_snapshot.to_string(),"cycleEligibleCount": value.cycle_eligible_count.to_string(),"cycleProcessedCount": value.cycle_processed_count.to_string(),"bump": value.bump.to_string()})
}
pub fn challenge_size(value: &setl8_sdk::bindings_vault::ChallengeSize) -> Value {
    json!({"size": value.size.to_string(),"cost": value.cost.to_string()})
}
pub fn bytes(s: &str) -> Vec<u8> {
    (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap())
        .collect()
}
pub fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}
pub fn key(s: &str) -> setl8_sdk::Pubkey {
    s.parse().unwrap()
}
pub fn input(c: &Value) -> setl8_sdk::p30_devnet::PurchaseInput {
    setl8_sdk::p30_devnet::PurchaseInput {
        trader: key(c["trader"].as_str().unwrap()),
        next_challenge_id: c["challengeId"].as_str().unwrap().parse().unwrap(),
        tier_index: c["tierIndex"].as_u64().unwrap().try_into().unwrap(),
        mint: if c["mint"] == "usdc" {
            setl8_sdk::p30_devnet::TestMint::Usdc
        } else {
            setl8_sdk::p30_devnet::TestMint::Usdt
        },
    }
}
pub fn receipt(c: &Value) -> setl8_sdk::p30_devnet::ReceiptExpectation {
    setl8_sdk::p30_devnet::ReceiptExpectation {
        purchase: input(c),
        size_s: 2500000000,
        genesis_hash: c["opened"]["expected"]["genesisHash"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_str().unwrap().parse::<u8>().unwrap())
            .collect::<Vec<_>>()
            .try_into()
            .unwrap(),
    }
}
pub fn decode(
    ctx: &setl8_sdk::p30_devnet::Context,
    name: &str,
    address: &setl8_sdk::Pubkey,
    owner: &setl8_sdk::Pubkey,
    b: &[u8],
) -> Result<Value, setl8_sdk::DecodeError> {
    match name {
        "TradingAccount" => ctx
            .decode_trading_account(address, owner, b)
            .map(|x| trading_account(&x)),
        "WalletProfile" => ctx
            .decode_wallet_profile(address, owner, b)
            .map(|x| wallet_profile(&x)),
        "SectorConfig" => ctx
            .decode_sector_config(address, owner, b)
            .map(|x| sector_config(&x)),
        "RuleSet" => ctx.decode_ruleset(address, owner, b).map(|x| rule_set(&x)),
        "ProductRegistry" => ctx
            .decode_product_registry(address, owner, b)
            .map(|x| product_registry(&x)),
        "TraderState" => ctx
            .decode_trader_state(address, owner, b)
            .map(|x| trader_state(&x)),
        "VaultState" => ctx
            .decode_vault_state(address, owner, b)
            .map(|x| vault_state(&x)),
        _ => Err(setl8_sdk::DecodeError::InvalidValue),
    }
}
pub fn evaluate(c: &Value) -> Value {
    let ctx =
        setl8_sdk::p30_devnet::Context::new(&setl8_sdk::p30_devnet::reviewed_descriptor()).unwrap();
    let request = input(c);
    let ix = ctx.build_open_account(&request).unwrap();
    let records = c["records"]
        .as_object()
        .unwrap()
        .iter()
        .map(|(name, r)| {
            (
                name.clone(),
                decode(
                    &ctx,
                    name,
                    &key(r["address"].as_str().unwrap()),
                    &key(r["owner"].as_str().unwrap()),
                    &bytes(r["data"].as_str().unwrap()),
                )
                .unwrap(),
            )
        })
        .collect::<serde_json::Map<_, _>>();
    let opened = ctx
        .decode_opened_receipt(
            &key(setl8_sdk::p30_devnet::reviewed_descriptor()["levProgramId"].as_str()),
            &bytes(c["opened"]["data"].as_str().unwrap()),
            &receipt(c),
        )
        .unwrap();
    let tx = ctx
        .compile_purchase(
            &request,
            [7; 32],
            c["priorityFee"].as_str().map(|x| x.parse().unwrap()),
        )
        .unwrap();
    json!({"records":records,"opened":opened_value(&opened),"data":hex(&ix.data),"metas":ix.accounts.iter().map(|m|json!({"pubkey":m.pubkey.to_string(),"isSigner":m.is_signer,"isWritable":m.is_writable})).collect::<Vec<_>>(),"packetSize":tx.transaction_size,"packet":hex(&tx.unsigned_transaction)})
}
fn opened_value(v: &setl8_sdk::extended_generated::Opened) -> Value {
    opened(v)
}
