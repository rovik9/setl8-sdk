use crate::wire::{DecodeError, Reader};
use crate::{DevelopmentConfig, Pubkey};
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Session {
    pub start_min: u16,
    pub end_min: u16,
}
pub(crate) fn read_session(reader: &mut Reader<'_>) -> Result<Session, DecodeError> {
    Ok(Session {
        start_min: reader.u16()?,
        end_min: reader.u16()?,
    })
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SectorConfig {
    pub admin_a: Pubkey,
    pub admin_b: Pubkey,
    pub evaluator: Pubkey,
    pub vault_program: Pubkey,
    pub sl8_wallet: Pubkey,
    pub current_ruleset: u16,
    pub market_count: u16,
    pub paused: u8,
    pub bump: u8,
    pub pass_delay_secs: u32,
    pub max_payout_per_window: u64,
    pub window_secs: u32,
    pub window_start: i64,
    pub window_total: u64,
    pub reserved: [u8; 64],
}
pub(crate) fn read_sector_config(reader: &mut Reader<'_>) -> Result<SectorConfig, DecodeError> {
    Ok(SectorConfig {
        admin_a: reader.pubkey()?,
        admin_b: reader.pubkey()?,
        evaluator: reader.pubkey()?,
        vault_program: reader.pubkey()?,
        sl8_wallet: reader.pubkey()?,
        current_ruleset: reader.u16()?,
        market_count: reader.u16()?,
        paused: reader.u8()?,
        bump: reader.u8()?,
        pass_delay_secs: reader.u32()?,
        max_payout_per_window: reader.u64()?,
        window_secs: reader.u32()?,
        window_start: reader.i64()?,
        window_total: reader.u64()?,
        reserved: reader.array::<64>()?,
    })
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RuleSet {
    pub version: u16,
    pub fee_bps: u16,
    pub tier_count: u8,
    pub ladder_len: u8,
    pub leverage_x: [u16; 8],
    pub holding_fee_e6: [u32; 8],
    pub commission_e6: [u32; 8],
    pub tier_size: [u64; 10],
    pub tier_cost: [u64; 10],
    pub reset_ladder_bps: [u16; 5],
    pub spread_e6: [u16; 128],
    pub bump: u8,
    pub reserved: [u8; 31],
}
pub(crate) fn read_rule_set(reader: &mut Reader<'_>) -> Result<RuleSet, DecodeError> {
    Ok(RuleSet {
        version: reader.u16()?,
        fee_bps: reader.u16()?,
        tier_count: reader.u8()?,
        ladder_len: reader.u8()?,
        leverage_x: [
            reader.u16()?,
            reader.u16()?,
            reader.u16()?,
            reader.u16()?,
            reader.u16()?,
            reader.u16()?,
            reader.u16()?,
            reader.u16()?,
        ],
        holding_fee_e6: [
            reader.u32()?,
            reader.u32()?,
            reader.u32()?,
            reader.u32()?,
            reader.u32()?,
            reader.u32()?,
            reader.u32()?,
            reader.u32()?,
        ],
        commission_e6: [
            reader.u32()?,
            reader.u32()?,
            reader.u32()?,
            reader.u32()?,
            reader.u32()?,
            reader.u32()?,
            reader.u32()?,
            reader.u32()?,
        ],
        tier_size: [
            reader.u64()?,
            reader.u64()?,
            reader.u64()?,
            reader.u64()?,
            reader.u64()?,
            reader.u64()?,
            reader.u64()?,
            reader.u64()?,
            reader.u64()?,
            reader.u64()?,
        ],
        tier_cost: [
            reader.u64()?,
            reader.u64()?,
            reader.u64()?,
            reader.u64()?,
            reader.u64()?,
            reader.u64()?,
            reader.u64()?,
            reader.u64()?,
            reader.u64()?,
            reader.u64()?,
        ],
        reset_ladder_bps: [
            reader.u16()?,
            reader.u16()?,
            reader.u16()?,
            reader.u16()?,
            reader.u16()?,
        ],
        spread_e6: [
            reader.u16()?,
            reader.u16()?,
            reader.u16()?,
            reader.u16()?,
            reader.u16()?,
            reader.u16()?,
            reader.u16()?,
            reader.u16()?,
            reader.u16()?,
            reader.u16()?,
            reader.u16()?,
            reader.u16()?,
            reader.u16()?,
            reader.u16()?,
            reader.u16()?,
            reader.u16()?,
            reader.u16()?,
            reader.u16()?,
            reader.u16()?,
            reader.u16()?,
            reader.u16()?,
            reader.u16()?,
            reader.u16()?,
            reader.u16()?,
            reader.u16()?,
            reader.u16()?,
            reader.u16()?,
            reader.u16()?,
            reader.u16()?,
            reader.u16()?,
            reader.u16()?,
            reader.u16()?,
            reader.u16()?,
            reader.u16()?,
            reader.u16()?,
            reader.u16()?,
            reader.u16()?,
            reader.u16()?,
            reader.u16()?,
            reader.u16()?,
            reader.u16()?,
            reader.u16()?,
            reader.u16()?,
            reader.u16()?,
            reader.u16()?,
            reader.u16()?,
            reader.u16()?,
            reader.u16()?,
            reader.u16()?,
            reader.u16()?,
            reader.u16()?,
            reader.u16()?,
            reader.u16()?,
            reader.u16()?,
            reader.u16()?,
            reader.u16()?,
            reader.u16()?,
            reader.u16()?,
            reader.u16()?,
            reader.u16()?,
            reader.u16()?,
            reader.u16()?,
            reader.u16()?,
            reader.u16()?,
            reader.u16()?,
            reader.u16()?,
            reader.u16()?,
            reader.u16()?,
            reader.u16()?,
            reader.u16()?,
            reader.u16()?,
            reader.u16()?,
            reader.u16()?,
            reader.u16()?,
            reader.u16()?,
            reader.u16()?,
            reader.u16()?,
            reader.u16()?,
            reader.u16()?,
            reader.u16()?,
            reader.u16()?,
            reader.u16()?,
            reader.u16()?,
            reader.u16()?,
            reader.u16()?,
            reader.u16()?,
            reader.u16()?,
            reader.u16()?,
            reader.u16()?,
            reader.u16()?,
            reader.u16()?,
            reader.u16()?,
            reader.u16()?,
            reader.u16()?,
            reader.u16()?,
            reader.u16()?,
            reader.u16()?,
            reader.u16()?,
            reader.u16()?,
            reader.u16()?,
            reader.u16()?,
            reader.u16()?,
            reader.u16()?,
            reader.u16()?,
            reader.u16()?,
            reader.u16()?,
            reader.u16()?,
            reader.u16()?,
            reader.u16()?,
            reader.u16()?,
            reader.u16()?,
            reader.u16()?,
            reader.u16()?,
            reader.u16()?,
            reader.u16()?,
            reader.u16()?,
            reader.u16()?,
            reader.u16()?,
            reader.u16()?,
            reader.u16()?,
            reader.u16()?,
            reader.u16()?,
            reader.u16()?,
            reader.u16()?,
            reader.u16()?,
            reader.u16()?,
            reader.u16()?,
            reader.u16()?,
        ],
        bump: reader.u8()?,
        reserved: reader.array::<31>()?,
    })
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Market {
    pub market_id: u16,
    pub class: u8,
    pub status: u8,
    pub feed_id: [u8; 32],
    pub max_age_secs: u16,
    pub qty_step: u64,
    pub qty_min: u64,
    pub max_notional_usd: u64,
    pub session_count: u8,
    pub sessions: [Session; 6],
    pub quote_conv_market: u16,
    pub bump: u8,
    pub reserved: [u8; 30],
}
pub(crate) fn read_market(reader: &mut Reader<'_>) -> Result<Market, DecodeError> {
    Ok(Market {
        market_id: reader.u16()?,
        class: reader.u8()?,
        status: reader.u8()?,
        feed_id: reader.array::<32>()?,
        max_age_secs: reader.u16()?,
        qty_step: reader.u64()?,
        qty_min: reader.u64()?,
        max_notional_usd: reader.u64()?,
        session_count: reader.u8()?,
        sessions: [
            read_session(reader)?,
            read_session(reader)?,
            read_session(reader)?,
            read_session(reader)?,
            read_session(reader)?,
            read_session(reader)?,
        ],
        quote_conv_market: reader.u16()?,
        bump: reader.u8()?,
        reserved: reader.array::<30>()?,
    })
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VaultState {
    pub usdc_mint: Pubkey,
    pub usdt_mint: Pubkey,
    pub usdc_pool: Pubkey,
    pub usdt_pool: Pubkey,
    pub sl8_wallet: Pubkey,
    pub usdc_floor: u64,
    pub usdt_floor: u64,
    pub floor_updated_at: i64,
    pub open_claims_count: u64,
    pub open_claims_total: u64,
    pub marketing_withdrawn_usdc: u64,
    pub marketing_withdrawn_usdt: u64,
    pub bond_principal_open_total: u64,
    pub bond_withdrawal_fees_retained: u64,
    pub cycle_id: u64,
    pub cycle_started_at: i64,
    pub cycle_active: bool,
    pub cycle_owed_snapshot: u64,
    pub cycle_available_snapshot: u64,
    pub cycle_eligible_count: u64,
    pub cycle_processed_count: u64,
    pub bump: u8,
}
pub(crate) fn read_vault_state(reader: &mut Reader<'_>) -> Result<VaultState, DecodeError> {
    Ok(VaultState {
        usdc_mint: reader.pubkey()?,
        usdt_mint: reader.pubkey()?,
        usdc_pool: reader.pubkey()?,
        usdt_pool: reader.pubkey()?,
        sl8_wallet: reader.pubkey()?,
        usdc_floor: reader.u64()?,
        usdt_floor: reader.u64()?,
        floor_updated_at: reader.i64()?,
        open_claims_count: reader.u64()?,
        open_claims_total: reader.u64()?,
        marketing_withdrawn_usdc: reader.u64()?,
        marketing_withdrawn_usdt: reader.u64()?,
        bond_principal_open_total: reader.u64()?,
        bond_withdrawal_fees_retained: reader.u64()?,
        cycle_id: reader.u64()?,
        cycle_started_at: reader.i64()?,
        cycle_active: reader.bool()?,
        cycle_owed_snapshot: reader.u64()?,
        cycle_available_snapshot: reader.u64()?,
        cycle_eligible_count: reader.u64()?,
        cycle_processed_count: reader.u64()?,
        bump: reader.u8()?,
    })
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AccountAbandoned {
    pub account: Pubkey,
    pub trader: Pubkey,
    pub time: i64,
}
pub(crate) fn read_account_abandoned(
    reader: &mut Reader<'_>,
) -> Result<AccountAbandoned, DecodeError> {
    Ok(AccountAbandoned {
        account: reader.pubkey()?,
        trader: reader.pubkey()?,
        time: reader.i64()?,
    })
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AccountFailed {
    pub account: Pubkey,
    pub reason: u8,
    pub b: i64,
    pub seq: u64,
    pub journal_hash: [u8; 32],
}
pub(crate) fn read_account_failed(reader: &mut Reader<'_>) -> Result<AccountFailed, DecodeError> {
    Ok(AccountFailed {
        account: reader.pubkey()?,
        reason: reader.u8()?,
        b: reader.i64()?,
        seq: reader.u64()?,
        journal_hash: reader.array::<32>()?,
    })
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AccountHeld {
    pub account: Pubkey,
    pub trader: Pubkey,
    pub evidence_hash: [u8; 32],
}
pub(crate) fn read_account_held(reader: &mut Reader<'_>) -> Result<AccountHeld, DecodeError> {
    Ok(AccountHeld {
        account: reader.pubkey()?,
        trader: reader.pubkey()?,
        evidence_hash: reader.array::<32>()?,
    })
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AccountReset {
    pub prev_account: Pubkey,
    pub account: Pubkey,
    pub trader: Pubkey,
    pub prev_challenge_id: u64,
    pub challenge_id: u64,
    pub phase: u8,
    pub price: u64,
    pub fee: u64,
    pub payout_count: u64,
    pub time: i64,
}
pub(crate) fn read_account_reset(reader: &mut Reader<'_>) -> Result<AccountReset, DecodeError> {
    Ok(AccountReset {
        prev_account: reader.pubkey()?,
        account: reader.pubkey()?,
        trader: reader.pubkey()?,
        prev_challenge_id: reader.u64()?,
        challenge_id: reader.u64()?,
        phase: reader.u8()?,
        price: reader.u64()?,
        fee: reader.u64()?,
        payout_count: reader.u64()?,
        time: reader.i64()?,
    })
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EvaluatorChanged {
    pub old: Pubkey,
    pub new: Pubkey,
}
pub(crate) fn read_evaluator_changed(
    reader: &mut Reader<'_>,
) -> Result<EvaluatorChanged, DecodeError> {
    Ok(EvaluatorChanged {
        old: reader.pubkey()?,
        new: reader.pubkey()?,
    })
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EventLog {
    pub account: Pubkey,
    pub seq: u64,
    pub event_bytes: Vec<u8>,
    pub proof_bytes: Vec<u8>,
}
pub(crate) fn read_event_log(reader: &mut Reader<'_>) -> Result<EventLog, DecodeError> {
    Ok(EventLog {
        account: reader.pubkey()?,
        seq: reader.u64()?,
        event_bytes: reader.bytes()?,
        proof_bytes: reader.bytes()?,
    })
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HoldReleased {
    pub account: Pubkey,
    pub trader: Pubkey,
}
pub(crate) fn read_hold_released(reader: &mut Reader<'_>) -> Result<HoldReleased, DecodeError> {
    Ok(HoldReleased {
        account: reader.pubkey()?,
        trader: reader.pubkey()?,
    })
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LimitsChanged {
    pub old_pass_delay_secs: u32,
    pub old_max_payout_per_window: u64,
    pub old_window_secs: u32,
    pub new_pass_delay_secs: u32,
    pub new_max_payout_per_window: u64,
    pub new_window_secs: u32,
}
pub(crate) fn read_limits_changed(reader: &mut Reader<'_>) -> Result<LimitsChanged, DecodeError> {
    Ok(LimitsChanged {
        old_pass_delay_secs: reader.u32()?,
        old_max_payout_per_window: reader.u64()?,
        old_window_secs: reader.u32()?,
        new_pass_delay_secs: reader.u32()?,
        new_max_payout_per_window: reader.u64()?,
        new_window_secs: reader.u32()?,
    })
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MarketCreated {
    pub market_id: u16,
    pub class: u8,
    pub feed_id: [u8; 32],
}
pub(crate) fn read_market_created(reader: &mut Reader<'_>) -> Result<MarketCreated, DecodeError> {
    Ok(MarketCreated {
        market_id: reader.u16()?,
        class: reader.u8()?,
        feed_id: reader.array::<32>()?,
    })
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MarketFeedChanged {
    pub market_id: u16,
    pub old_feed: [u8; 32],
    pub new_feed: [u8; 32],
    pub slot: u64,
}
pub(crate) fn read_market_feed_changed(
    reader: &mut Reader<'_>,
) -> Result<MarketFeedChanged, DecodeError> {
    Ok(MarketFeedChanged {
        market_id: reader.u16()?,
        old_feed: reader.array::<32>()?,
        new_feed: reader.array::<32>()?,
        slot: reader.u64()?,
    })
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MarketUpdated {
    pub market_id: u16,
}
pub(crate) fn read_market_updated(reader: &mut Reader<'_>) -> Result<MarketUpdated, DecodeError> {
    Ok(MarketUpdated {
        market_id: reader.u16()?,
    })
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Opened {
    pub account: Pubkey,
    pub trader: Pubkey,
    pub challenge_id: u64,
    pub size_s: u64,
    pub tier_index: u8,
    pub phase: u8,
    pub ruleset_version: u16,
    pub genesis_hash: [u8; 32],
    pub time: i64,
}
pub(crate) fn read_opened(reader: &mut Reader<'_>) -> Result<Opened, DecodeError> {
    Ok(Opened {
        account: reader.pubkey()?,
        trader: reader.pubkey()?,
        challenge_id: reader.u64()?,
        size_s: reader.u64()?,
        tier_index: reader.u8()?,
        phase: reader.u8()?,
        ruleset_version: reader.u16()?,
        genesis_hash: reader.array::<32>()?,
        time: reader.i64()?,
    })
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PassCancelled {
    pub account: Pubkey,
    pub phase: u8,
    pub time: i64,
}
pub(crate) fn read_pass_cancelled(reader: &mut Reader<'_>) -> Result<PassCancelled, DecodeError> {
    Ok(PassCancelled {
        account: reader.pubkey()?,
        phase: reader.u8()?,
        time: reader.i64()?,
    })
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PassConfirmed {
    pub account: Pubkey,
    pub phase: u8,
    pub amount: u64,
    pub b: i64,
    pub seq: u64,
    pub journal_hash: [u8; 32],
    pub eligible_at: i64,
}
pub(crate) fn read_pass_confirmed(reader: &mut Reader<'_>) -> Result<PassConfirmed, DecodeError> {
    Ok(PassConfirmed {
        account: reader.pubkey()?,
        phase: reader.u8()?,
        amount: reader.u64()?,
        b: reader.i64()?,
        seq: reader.u64()?,
        journal_hash: reader.array::<32>()?,
        eligible_at: reader.i64()?,
    })
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PassFinalized {
    pub account: Pubkey,
    pub phase: u8,
    pub to_phase: u8,
    pub amount: u64,
    pub request_id: u64,
    pub tally_count: u64,
    pub tally_total: u64,
    pub window_total: u64,
    pub time: i64,
}
pub(crate) fn read_pass_finalized(reader: &mut Reader<'_>) -> Result<PassFinalized, DecodeError> {
    Ok(PassFinalized {
        account: reader.pubkey()?,
        phase: reader.u8()?,
        to_phase: reader.u8()?,
        amount: reader.u64()?,
        request_id: reader.u64()?,
        tally_count: reader.u64()?,
        tally_total: reader.u64()?,
        window_total: reader.u64()?,
        time: reader.i64()?,
    })
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PassRejected {
    pub account: Pubkey,
    pub phase: u8,
    pub reason: u8,
}
pub(crate) fn read_pass_rejected(reader: &mut Reader<'_>) -> Result<PassRejected, DecodeError> {
    Ok(PassRejected {
        account: reader.pubkey()?,
        phase: reader.u8()?,
        reason: reader.u8()?,
    })
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PassRequested {
    pub account: Pubkey,
    pub phase: u8,
    pub amount: u64,
    pub b: i64,
    pub seq: u64,
    pub journal_hash: [u8; 32],
    pub time: i64,
}
pub(crate) fn read_pass_requested(reader: &mut Reader<'_>) -> Result<PassRequested, DecodeError> {
    Ok(PassRequested {
        account: reader.pubkey()?,
        phase: reader.u8()?,
        amount: reader.u64()?,
        b: reader.i64()?,
        seq: reader.u64()?,
        journal_hash: reader.array::<32>()?,
        time: reader.i64()?,
    })
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PassVetoed {
    pub account: Pubkey,
    pub phase: u8,
    pub admin_a: Pubkey,
    pub admin_b: Pubkey,
    pub slot: u64,
}
pub(crate) fn read_pass_vetoed(reader: &mut Reader<'_>) -> Result<PassVetoed, DecodeError> {
    Ok(PassVetoed {
        account: reader.pubkey()?,
        phase: reader.u8()?,
        admin_a: reader.pubkey()?,
        admin_b: reader.pubkey()?,
        slot: reader.u64()?,
    })
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PausedChanged {
    pub paused: bool,
}
pub(crate) fn read_paused_changed(reader: &mut Reader<'_>) -> Result<PausedChanged, DecodeError> {
    Ok(PausedChanged {
        paused: reader.bool()?,
    })
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PhaseAdvanced {
    pub account: Pubkey,
    pub from_phase: u8,
    pub to_phase: u8,
    pub time: i64,
}
pub(crate) fn read_phase_advanced(reader: &mut Reader<'_>) -> Result<PhaseAdvanced, DecodeError> {
    Ok(PhaseAdvanced {
        account: reader.pubkey()?,
        from_phase: reader.u8()?,
        to_phase: reader.u8()?,
        time: reader.i64()?,
    })
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RuleSetCreated {
    pub version: u16,
}
pub(crate) fn read_rule_set_created(
    reader: &mut Reader<'_>,
) -> Result<RuleSetCreated, DecodeError> {
    Ok(RuleSetCreated {
        version: reader.u16()?,
    })
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ViolationFail {
    pub account: Pubkey,
    pub trader: Pubkey,
    pub evidence_hash: [u8; 32],
}
pub(crate) fn read_violation_fail(reader: &mut Reader<'_>) -> Result<ViolationFail, DecodeError> {
    Ok(ViolationFail {
        account: reader.pubkey()?,
        trader: reader.pubkey()?,
        evidence_hash: reader.array::<32>()?,
    })
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WalletBanned {
    pub trader: Pubkey,
    pub evidence_hash: [u8; 32],
}
pub(crate) fn read_wallet_banned(reader: &mut Reader<'_>) -> Result<WalletBanned, DecodeError> {
    Ok(WalletBanned {
        trader: reader.pubkey()?,
        evidence_hash: reader.array::<32>()?,
    })
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WalletUnbanned {
    pub trader: Pubkey,
}
pub(crate) fn read_wallet_unbanned(reader: &mut Reader<'_>) -> Result<WalletUnbanned, DecodeError> {
    Ok(WalletUnbanned {
        trader: reader.pubkey()?,
    })
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LevEvent {
    AccountAbandoned(AccountAbandoned),
    AccountFailed(AccountFailed),
    AccountHeld(AccountHeld),
    AccountReset(AccountReset),
    EvaluatorChanged(EvaluatorChanged),
    EventLog(EventLog),
    HoldReleased(HoldReleased),
    LimitsChanged(LimitsChanged),
    MarketCreated(MarketCreated),
    MarketFeedChanged(MarketFeedChanged),
    MarketUpdated(MarketUpdated),
    Opened(Opened),
    PassCancelled(PassCancelled),
    PassConfirmed(PassConfirmed),
    PassFinalized(PassFinalized),
    PassRejected(PassRejected),
    PassRequested(PassRequested),
    PassVetoed(PassVetoed),
    PausedChanged(PausedChanged),
    PhaseAdvanced(PhaseAdvanced),
    RuleSetCreated(RuleSetCreated),
    ViolationFail(ViolationFail),
    WalletBanned(WalletBanned),
    WalletUnbanned(WalletUnbanned),
}
pub fn decode_lev_event_cpi(
    config: &DevelopmentConfig,
    program: &Pubkey,
    data: &[u8],
) -> Result<LevEvent, DecodeError> {
    if program != config.lev_program_id() {
        return Err(DecodeError::WrongOwner);
    }
    let mut reader = Reader::new(data);
    if reader.array::<8>()? != crate::generated::EVENT_CPI_TAG {
        return Err(DecodeError::InvalidDiscriminator);
    }
    let event = match reader.array::<8>()? {
        [214, 162, 207, 60, 170, 185, 219, 141] => {
            LevEvent::AccountAbandoned(read_account_abandoned(&mut reader)?)
        }
        [132, 17, 214, 94, 52, 93, 161, 54] => {
            LevEvent::AccountFailed(read_account_failed(&mut reader)?)
        }
        [96, 72, 221, 42, 10, 57, 218, 152] => {
            LevEvent::AccountHeld(read_account_held(&mut reader)?)
        }
        [124, 143, 144, 228, 12, 116, 90, 28] => {
            LevEvent::AccountReset(read_account_reset(&mut reader)?)
        }
        [12, 12, 243, 154, 228, 113, 169, 32] => {
            LevEvent::EvaluatorChanged(read_evaluator_changed(&mut reader)?)
        }
        [231, 114, 158, 102, 113, 250, 51, 152] => LevEvent::EventLog(read_event_log(&mut reader)?),
        [168, 49, 116, 33, 191, 86, 197, 90] => {
            LevEvent::HoldReleased(read_hold_released(&mut reader)?)
        }
        [124, 11, 98, 161, 150, 103, 33, 110] => {
            LevEvent::LimitsChanged(read_limits_changed(&mut reader)?)
        }
        [88, 184, 130, 231, 226, 84, 6, 58] => {
            LevEvent::MarketCreated(read_market_created(&mut reader)?)
        }
        [65, 124, 205, 139, 141, 132, 37, 58] => {
            LevEvent::MarketFeedChanged(read_market_feed_changed(&mut reader)?)
        }
        [170, 51, 74, 147, 116, 168, 217, 251] => {
            LevEvent::MarketUpdated(read_market_updated(&mut reader)?)
        }
        [166, 172, 97, 9, 77, 76, 189, 109] => LevEvent::Opened(read_opened(&mut reader)?),
        [118, 163, 159, 227, 130, 97, 108, 76] => {
            LevEvent::PassCancelled(read_pass_cancelled(&mut reader)?)
        }
        [95, 153, 214, 34, 229, 159, 86, 144] => {
            LevEvent::PassConfirmed(read_pass_confirmed(&mut reader)?)
        }
        [217, 131, 13, 241, 233, 18, 228, 15] => {
            LevEvent::PassFinalized(read_pass_finalized(&mut reader)?)
        }
        [222, 33, 164, 119, 4, 189, 20, 227] => {
            LevEvent::PassRejected(read_pass_rejected(&mut reader)?)
        }
        [206, 130, 251, 227, 33, 49, 9, 167] => {
            LevEvent::PassRequested(read_pass_requested(&mut reader)?)
        }
        [1, 136, 235, 125, 243, 113, 123, 224] => {
            LevEvent::PassVetoed(read_pass_vetoed(&mut reader)?)
        }
        [12, 10, 153, 247, 60, 115, 137, 69] => {
            LevEvent::PausedChanged(read_paused_changed(&mut reader)?)
        }
        [123, 52, 118, 23, 154, 234, 206, 41] => {
            LevEvent::PhaseAdvanced(read_phase_advanced(&mut reader)?)
        }
        [126, 104, 27, 112, 104, 208, 15, 91] => {
            LevEvent::RuleSetCreated(read_rule_set_created(&mut reader)?)
        }
        [211, 35, 232, 163, 3, 7, 206, 232] => {
            LevEvent::ViolationFail(read_violation_fail(&mut reader)?)
        }
        [107, 49, 227, 83, 2, 62, 60, 208] => {
            LevEvent::WalletBanned(read_wallet_banned(&mut reader)?)
        }
        [142, 178, 25, 18, 247, 67, 115, 236] => {
            LevEvent::WalletUnbanned(read_wallet_unbanned(&mut reader)?)
        }
        _ => return Err(DecodeError::InvalidDiscriminator),
    };
    reader.finish()?;
    Ok(event)
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ProgramErrorInfo {
    pub code: u32,
    pub name: &'static str,
    pub message: &'static str,
}
pub fn decode_program_error(
    config: &DevelopmentConfig,
    program: &Pubkey,
    code: u32,
) -> Option<ProgramErrorInfo> {
    if program == config.lev_program_id() {
        match code {
6000 => Some(ProgramErrorInfo { code, name: "Unauthorized", message: "wrong signer for an admin or evaluator instruction" }),
6001 => Some(ProgramErrorInfo { code, name: "Paused", message: "sector paused" }),
6002 => Some(ProgramErrorInfo { code, name: "WalletCapReached", message: "5 active accounts already" }),
6003 => Some(ProgramErrorInfo { code, name: "InvalidTier", message: "tier index not in the rule set" }),
6004 => Some(ProgramErrorInfo { code, name: "AccountNotActive", message: "account status is not Active" }),
6005 => Some(ProgramErrorInfo { code, name: "AccountLocked", message: "exposure-increasing fill while the account is locked" }),
6006 => Some(ProgramErrorInfo { code, name: "MarketUnknown", message: "market account missing or wrong" }),
6007 => Some(ProgramErrorInfo { code, name: "BadSequence", message: "first_seq or prev_hash mismatch" }),
6008 => Some(ProgramErrorInfo { code, name: "TimeBackwards", message: "event time before the last batch or the previous event" }),
6009 => Some(ProgramErrorInfo { code, name: "TimeInFuture", message: "event time beyond now + 2 s" }),
6010 => Some(ProgramErrorInfo { code, name: "BadPriceProof", message: "price proof feed id, value or age check failed" }),
6011 => Some(ProgramErrorInfo { code, name: "PnlMismatch", message: "Close.pnl differs from the program's computation" }),
6012 => Some(ProgramErrorInfo { code, name: "QuickMismatch", message: "quick or credited amount is wrong" }),
6013 => Some(ProgramErrorInfo { code, name: "FeeInvalid", message: "negative fee amount" }),
6014 => Some(ProgramErrorInfo { code, name: "TightStartInvalid", message: "tight-mode start check failed" }),
6015 => Some(ProgramErrorInfo { code, name: "FloorFormulaMismatch", message: "l_level does not follow the formula, or fell" }),
6016 => Some(ProgramErrorInfo { code, name: "BreachInvalid", message: "breach check failed" }),
6017 => Some(ProgramErrorInfo { code, name: "FailInvalid", message: "fail check failed" }),
6018 => Some(ProgramErrorInfo { code, name: "QuickLimitExceeded", message: "quick profit above the limit without a fail" }),
6019 => Some(ProgramErrorInfo { code, name: "PassPending", message: "journal posted while a pass is pending" }),
6020 => Some(ProgramErrorInfo { code, name: "NotFlat", message: "account is not flat" }),
6021 => Some(ProgramErrorInfo { code, name: "TargetNotReached", message: "balance is below the pass target" }),
6022 => Some(ProgramErrorInfo { code, name: "NoPendingPass", message: "no pending pass in the required state" }),
6023 => Some(ProgramErrorInfo { code, name: "PassDelayNotElapsed", message: "pass delay has not elapsed" }),
6024 => Some(ProgramErrorInfo { code, name: "DailyPayoutCapReached", message: "daily payout cap reached" }),
6025 => Some(ProgramErrorInfo { code, name: "PayoutNotAccepted", message: "vault did not accept the payout" }),
6026 => Some(ProgramErrorInfo { code, name: "ReturnDataInvalid", message: "vault return data missing or from the wrong program" }),
6027 => Some(ProgramErrorInfo { code, name: "ResetNotAllowed", message: "previous account is not locally Failed" }),
6028 => Some(ProgramErrorInfo { code, name: "WrongPhase", message: "operation not valid in this phase" }),
6029 => Some(ProgramErrorInfo { code, name: "MathOverflow", message: "arithmetic overflow" }),
6030 => Some(ProgramErrorInfo { code, name: "CloseTooEarly", message: "account closed before 7 days in a terminal state" }),
6031 => Some(ProgramErrorInfo { code, name: "RuleSetMissing", message: "rule set version not found" }),
6032 => Some(ProgramErrorInfo { code, name: "BatchTooLarge", message: "more than 8 events or 3 proofs in a batch" }),
6033 => Some(ProgramErrorInfo { code, name: "CancelTooEarly", message: "cancel_pass before 1 hour" }),
6034 => Some(ProgramErrorInfo { code, name: "InvalidLimits", message: "pass delay outside 1 to 6 days, or zero cap or zero window" }),
6035 => Some(ProgramErrorInfo { code, name: "WalletBanned", message: "wallet is banned" }),
6036 => Some(ProgramErrorInfo { code, name: "EvidenceMissing", message: "evidence hash is missing or zero" }),
6037 => Some(ProgramErrorInfo { code, name: "AccountHeld", message: "account is held for review" }),
6038 => Some(ProgramErrorInfo { code, name: "NotHeld", message: "account is not held" }),
6039 => Some(ProgramErrorInfo { code, name: "InvalidFlag", message: "a flag byte is not 0 or 1" }),
6040 => Some(ProgramErrorInfo { code, name: "InvalidTokenAccount", message: "token account has the wrong owner or mint" }),
6041 => Some(ProgramErrorInfo { code, name: "InvalidVaultProgram", message: "vault program account does not match the configured vault" }),
6042 => Some(ProgramErrorInfo { code, name: "EngineStateMismatch", message: "stored account fields disagree with the engine state" }),
6043 => Some(ProgramErrorInfo { code, name: "BadPrevHash", message: "batch.prev_hash is not the stored journal_hash" }),
6044 => Some(ProgramErrorInfo { code, name: "EmptyBatch", message: "the batch has no events" }),
6045 => Some(ProgramErrorInfo { code, name: "BatchMalformed", message: "the batch bytes do not decode (truncated, trailing bytes, unknown tag or enum value, bad boolean)" }),
6046 => Some(ProgramErrorInfo { code, name: "ProofIndexOutOfRange", message: "an event refers to a proof index that does not exist" }),
6047 => Some(ProgramErrorInfo { code, name: "ProofMissing", message: "a decisive event carries no price proof" }),
6048 => Some(ProgramErrorInfo { code, name: "ProofWrongFeed", message: "proof feed id is not the market's current feed" }),
6049 => Some(ProgramErrorInfo { code, name: "ProofTooOld", message: "proof is older than the market's max age" }),
6050 => Some(ProgramErrorInfo { code, name: "ProofInFuture", message: "proof is more than 2 s ahead of the event" }),
6051 => Some(ProgramErrorInfo { code, name: "ProofUnknownSource", message: "proof source is not supported" }),
6052 => Some(ProgramErrorInfo { code, name: "ProofMockNotAllowed", message: "mock proofs are only accepted by the localnet build" }),
6053 => Some(ProgramErrorInfo { code, name: "ProofBadSignedUpdate", message: "proof signed_update has the wrong shape for its source" }),
6054 => Some(ProgramErrorInfo { code, name: "ProofValueInvalid", message: "proof value is not a positive price that fits" }),
6055 => Some(ProgramErrorInfo { code, name: "EventPriceMismatch", message: "event price differs from the price derived from the proof and the spread" }),
6056 => Some(ProgramErrorInfo { code, name: "PriceInvalid", message: "an event price is zero" }),
6057 => Some(ProgramErrorInfo { code, name: "MarketDisabled", message: "market is disabled" }),
6058 => Some(ProgramErrorInfo { code, name: "MarketReduceOnly", message: "market is reduce-only: opening or adding is refused" }),
6059 => Some(ProgramErrorInfo { code, name: "MarketClosed", message: "market is outside its session windows" }),
6060 => Some(ProgramErrorInfo { code, name: "QuantityInvalid", message: "quantity is zero, off the step or below the minimum" }),
6061 => Some(ProgramErrorInfo { code, name: "TimerInvalid", message: "close timer_start is after the close time" }),
6062 => Some(ProgramErrorInfo { code, name: "CreditMismatch", message: "credited amount is wrong" }),
6063 => Some(ProgramErrorInfo { code, name: "TightAlreadyOn", message: "tight mode is already on" }),
6064 => Some(ProgramErrorInfo { code, name: "TightNotOn", message: "tight mode is not on" }),
6065 => Some(ProgramErrorInfo { code, name: "TightStartPOpen", message: "open profit is not above 1% of S" }),
6066 => Some(ProgramErrorInfo { code, name: "TightStartGPeak", message: "g_peak is negative or above the open profit" }),
6067 => Some(ProgramErrorInfo { code, name: "TightStartR", message: "r differs from the closed balance" }),
6068 => Some(ProgramErrorInfo { code, name: "TightStartLStart", message: "l_start differs from min(static floor + 4% S, r)" }),
6069 => Some(ProgramErrorInfo { code, name: "TightStartLLevel", message: "l_level differs from the tight-start formula" }),
6070 => Some(ProgramErrorInfo { code, name: "FloorNotRaised", message: "g_peak is not above the stored peak" }),
6071 => Some(ProgramErrorInfo { code, name: "FloorLLevel", message: "l_level differs from the ratchet formula" }),
6072 => Some(ProgramErrorInfo { code, name: "TightEndNotFlat", message: "TightEnd in a batch that does not end flat" }),
6073 => Some(ProgramErrorInfo { code, name: "TightNotEnded", message: "batch ends flat but tight mode is still on" }),
6074 => Some(ProgramErrorInfo { code, name: "BreachLLevel", message: "breach l_level differs from the stored tight floor" }),
6075 => Some(ProgramErrorInfo { code, name: "BreachBalance", message: "breach b_after differs from the closed balance" }),
6076 => Some(ProgramErrorInfo { code, name: "BreachNotBelowFloor", message: "breach balance is above the tight floor" }),
6077 => Some(ProgramErrorInfo { code, name: "BreachBelowStaticFloor", message: "breach balance is at or below the static floor (that is a fail)" }),
6078 => Some(ProgramErrorInfo { code, name: "BreachNotFlat", message: "breach in a batch that does not end flat" }),
6079 => Some(ProgramErrorInfo { code, name: "FailEventNotAllowed", message: "Fail events are only posted through report_fail" }),
6080 => Some(ProgramErrorInfo { code, name: "MetaMissing", message: "the batch has no Meta event" }),
6081 => Some(ProgramErrorInfo { code, name: "MetaNotLast", message: "Meta is not the last event" }),
6082 => Some(ProgramErrorInfo { code, name: "MetaTwice", message: "the batch has more than one Meta event" }),
6083 => Some(ProgramErrorInfo { code, name: "EngineVersionMismatch", message: "Meta engine_version differs from the program's engine" }),
6084 => Some(ProgramErrorInfo { code, name: "PassAlreadyPending", message: "a pass is already requested or confirmed" }),
6085 => Some(ProgramErrorInfo { code, name: "TightModeOn", message: "tight mode is on" }),
6086 => Some(ProgramErrorInfo { code, name: "PhaseFailed", message: "the phase is failed (static floor or quick limit)" }),
6087 => Some(ProgramErrorInfo { code, name: "RejectReasonInvalid", message: "reject reason is not 0 (NotFlat), 1 (JournalBehind), 2 (TargetNotReached) or 3 (Other)" }),
6088 => Some(ProgramErrorInfo { code, name: "PayoutTallyInvalid", message: "the payout tally account does not parse" }),
6089 => Some(ProgramErrorInfo { code, name: "MustReportFail", message: "the batch ends flat at or below the static floor: use report_fail" }),
6090 => Some(ProgramErrorInfo { code, name: "FailReasonInvalid", message: "fail reason is not 0 (StaticFloor) or 1 (PhaseQuick)" }),
6091 => Some(ProgramErrorInfo { code, name: "FailReasonMismatch", message: "the Fail event's reason differs from the argument" }),
6092 => Some(ProgramErrorInfo { code, name: "FailMissing", message: "report_fail needs a Fail event" }),
6093 => Some(ProgramErrorInfo { code, name: "FailTwice", message: "the batch has more than one Fail event" }),
6094 => Some(ProgramErrorInfo { code, name: "FailNotBeforeMeta", message: "the Fail event is not the one right before Meta" }),
6095 => Some(ProgramErrorInfo { code, name: "FailNotFlat", message: "a failing batch must end flat" }),
6096 => Some(ProgramErrorInfo { code, name: "FailBalanceMismatch", message: "Fail.b_after differs from the closed balance" }),
6097 => Some(ProgramErrorInfo { code, name: "FailStaticFloorNotReached", message: "closed balance is above the static floor" }),
6098 => Some(ProgramErrorInfo { code, name: "FailQuickNotExceeded", message: "the quick tally is not above 0.028 S" }),
6099 => Some(ProgramErrorInfo { code, name: "QuickLimitNeedsPhaseQuick", message: "the quick tally is above the limit: the fail reason must be PhaseQuick" }),
6100 => Some(ProgramErrorInfo { code, name: "AlreadyHeld", message: "the account is already held" }),
6101 => Some(ProgramErrorInfo { code, name: "WalletHasHeldAccount", message: "the wallet has a held account" }),
6102 => Some(ProgramErrorInfo { code, name: "AccountNotTerminal", message: "the account is not in a terminal state" }),
6103 => Some(ProgramErrorInfo { code, name: "InvalidVaultAccount", message: "vault account is not the owned PDA of this challenge" }),
6104 => Some(ProgramErrorInfo { code, name: "ResetTierInvalid", message: "reset price: not exactly one tier has the failed account's size" }),
6105 => Some(ProgramErrorInfo { code, name: "ResetPhaseOutOfRange", message: "reset price: the failed phase is beyond the reset ladder" }),
6106 => Some(ProgramErrorInfo { code, name: "ResetPriceOverflow", message: "reset price: the price does not fit in a u64" }),
6107 => Some(ProgramErrorInfo { code, name: "AccountAlreadyReset", message: "the previous account was already reset" }),
6108 => Some(ProgramErrorInfo { code, name: "ViolationNoReset", message: "an account failed for a violation can never be reset" }),
6109 => Some(ProgramErrorInfo { code, name: "MarketUnpriced", message: "the market has no half-spread in the account's rule set: an exposure-increasing fill is refused" }),
6110 => Some(ProgramErrorInfo { code, name: "ReviewPending", message: "the account failed while held: both admins must release the hold or fail it for a violation first" }),
_ => None, }
    } else if program == config.vault_program_id() {
        match code {
6000 => Some(ProgramErrorInfo { code, name: "Unauthorized", message: "sector_authority does not match the registered product's derived CPI authority" }),
6001 => Some(ProgramErrorInfo { code, name: "ProductNotActive", message: "product is not active" }),
6002 => Some(ProgramErrorInfo { code, name: "MissingMultisigSignature", message: "both sl8_admin and rov_admin must sign and match the configured admin pubkeys" }),
6003 => Some(ProgramErrorInfo { code, name: "ProductAlreadyRegistered", message: "a product with this product_program_id is already registered" }),
6004 => Some(ProgramErrorInfo { code, name: "TooManyChallengeSizes", message: "challenge_sizes exceeds MAX_CHALLENGE_SIZES" }),
6005 => Some(ProgramErrorInfo { code, name: "InvalidTraderStatus", message: "trader state is not in a status that allows this action" }),
6006 => Some(ProgramErrorInfo { code, name: "InvalidChallengeTier", message: "(account_size, amount) is not a challenge tier registered for this product" }),
6007 => Some(ProgramErrorInfo { code, name: "WrongAmount", message: "amount does not match the required price" }),
6008 => Some(ProgramErrorInfo { code, name: "PayoutCapReached", message: "payout cap for this challenge has been reached" }),
6009 => Some(ProgramErrorInfo { code, name: "RequestIdMismatch", message: "proposed_request_id does not match the vault's expected next request id" }),
6010 => Some(ProgramErrorInfo { code, name: "NotAbandonable", message: "challenge is not past its inactivity window" }),
6011 => Some(ProgramErrorInfo { code, name: "ResetNotAllowed", message: "this record cannot be reset (not Failed, or already reset once)" }),
6012 => Some(ProgramErrorInfo { code, name: "InvalidResetPhase", message: "reset_phase is outside the product's reset price table" }),
6013 => Some(ProgramErrorInfo { code, name: "TooManyResetPhases", message: "reset_price_bps exceeds MAX_RESET_PHASES" }),
6014 => Some(ProgramErrorInfo { code, name: "ProductAlreadyPaused", message: "product is already paused" }),
6015 => Some(ProgramErrorInfo { code, name: "ZeroAmount", message: "amount must be greater than zero" }),
6016 => Some(ProgramErrorInfo { code, name: "MathOverflow", message: "arithmetic overflow" }),
6017 => Some(ProgramErrorInfo { code, name: "InvalidMint", message: "mint is not a valid classic-SPL Mint, or is not one of the vault's mints" }),
6018 => Some(ProgramErrorInfo { code, name: "DuplicateMint", message: "usdc_mint and usdt_mint must be two different mints" }),
6019 => Some(ProgramErrorInfo { code, name: "InvalidDecimals", message: "mint must have exactly 6 decimals" }),
6020 => Some(ProgramErrorInfo { code, name: "WrongTokenProgram", message: "account is not owned by the classic SPL Token program" }),
6021 => Some(ProgramErrorInfo { code, name: "InvalidTokenAccount", message: "token account has the wrong owner or mint for this payment" }),
6022 => Some(ProgramErrorInfo { code, name: "TraderWalletMismatch", message: "trader must be the same wallet as the trader_wallet argument" }),
6023 => Some(ProgramErrorInfo { code, name: "InsufficientTokenBalance", message: "trader's token account does not hold enough to pay this amount" }),
6024 => Some(ProgramErrorInfo { code, name: "InvalidFeeSplit", message: "the product's fee_split_bps is above 10_000" }),
6025 => Some(ProgramErrorInfo { code, name: "CycleInProgress", message: "a heartbeat cycle is already in progress" }),
6026 => Some(ProgramErrorInfo { code, name: "NoCycleInProgress", message: "no heartbeat cycle is in progress" }),
6027 => Some(ProgramErrorInfo { code, name: "HeartbeatTooEarly", message: "the minimum gap since the last heartbeat cycle started has not elapsed" }),
6028 => Some(ProgramErrorInfo { code, name: "CycleIncomplete", message: "not every eligible claim has been processed this cycle" }),
6029 => Some(ProgramErrorInfo { code, name: "ClaimNotEligible", message: "claim is not eligible for this cycle (created during it)" }),
6030 => Some(ProgramErrorInfo { code, name: "ClaimAlreadySettled", message: "claim was already processed this cycle" }),
6031 => Some(ProgramErrorInfo { code, name: "InvalidClaim", message: "not a valid payout claim: wrong owner, layout or address, or a malformed batch" }),
6032 => Some(ProgramErrorInfo { code, name: "BatchTooLarge", message: "too many claims in one settle_claims batch" }),
6033 => Some(ProgramErrorInfo { code, name: "EmptyBatch", message: "settle_claims needs at least one claim" }),
6034 => Some(ProgramErrorInfo { code, name: "InvalidTally", message: "the payout_tally account is not the product's canonical payout-tally address" }),
6035 => Some(ProgramErrorInfo { code, name: "BondTermInvalid", message: "not a valid bond term" }),
6036 => Some(ProgramErrorInfo { code, name: "BondBelowMinimum", message: "bond principal is below the minimum" }),
6037 => Some(ProgramErrorInfo { code, name: "BondWalletCapExceeded", message: "this deposit would take the wallet above its open-principal cap" }),
6038 => Some(ProgramErrorInfo { code, name: "BondGlobalCapExceeded", message: "this deposit would take the vault above its global open-principal cap" }),
6039 => Some(ProgramErrorInfo { code, name: "BondLocked", message: "the bond is still inside its hard lock period" }),
6040 => Some(ProgramErrorInfo { code, name: "InvalidBondPosition", message: "not a valid bond position for this depositor and index" }),
6041 => Some(ProgramErrorInfo { code, name: "BondIndexMismatch", message: "deposit_index does not match the wallet's next bond index" }),
6042 => Some(ProgramErrorInfo { code, name: "WithdrawalExceedsReserve", message: "withdrawal exceeds what the pool's 25% reserve leaves available" }),
6043 => Some(ProgramErrorInfo { code, name: "ClaimsCeilingExceeded", message: "this request would take the vault's open claims above the hard ceiling" }),
6044 => Some(ProgramErrorInfo { code, name: "DuplicateChallengeSize", message: "two challenge sizes in the list have the same size; each size may appear only once" }),
_ => None, }
    } else {
        None
    }
}
pub const SECTOR_CONFIG_DISCRIMINATOR: [u8; 8] = [153, 185, 194, 58, 5, 92, 90, 64];
pub const RULE_SET_DISCRIMINATOR: [u8; 8] = [57, 66, 204, 128, 106, 151, 170, 243];
pub const MARKET_DISCRIMINATOR: [u8; 8] = [219, 190, 213, 55, 0, 227, 198, 154];
pub const VAULT_STATE_DISCRIMINATOR: [u8; 8] = [228, 196, 82, 165, 98, 210, 235, 152];
pub const OPEN_ACCOUNT_DISCRIMINATOR: [u8; 8] = [101, 152, 91, 243, 176, 36, 189, 101];
pub const RESET_ACCOUNT_DISCRIMINATOR: [u8; 8] = [17, 72, 171, 223, 38, 215, 14, 110];
pub const DEFAULT_SL8_ADMIN: Pubkey =
    solana_pubkey::pubkey!("SL89fcsKAuWYtkEJah86WLLBxCiHd1DeNczpsDjSHDJ");
pub const DEFAULT_ROV_ADMIN: Pubkey =
    solana_pubkey::pubkey!("RovSQZxURnNgNkf7WkzRJTnhSBuN6tdfG2CQxp3rzKZ");
pub const LOCALNET_SL8_ADMIN: Pubkey =
    solana_pubkey::pubkey!("9SWJUtUBp1AyqfmAAFffbRfb4Qnr2u6Jqek8vHZMkFKP");
pub const LOCALNET_ROV_ADMIN: Pubkey =
    solana_pubkey::pubkey!("D1EuhXLMWzz9Ypy9gkkwjpzVhEXi4RoDc6NQZv9og1m6");
