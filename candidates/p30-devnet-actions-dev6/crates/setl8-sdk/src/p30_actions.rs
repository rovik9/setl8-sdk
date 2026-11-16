//! One-account, unsigned P30 actions. Caller authenticates snapshots and receipts; no I/O or signing.
use crate::bindings::Wire;
use crate::bindings_vault::{PayoutClaim, ProductRegistry, TraderState, VaultState};
use crate::journal::{JournalBatch, JournalEvent};
use crate::p30_actions_spec::{spec, EXPECTED};
use crate::p30_descriptor::*;
use crate::p30_devnet::{self, TestMint};
use crate::transaction::{
    TransactionBuildError, TransactionFormat, UnsignedTransactionInput, UnsignedTransactionResult,
};
use crate::wire::Reader;
use crate::{
    AccountMeta, DecodeError, Instruction, Pubkey, RuleSet, SectorConfig, TradingAccount,
    WalletProfile,
};
use std::collections::BTreeMap;
const TOKEN: Pubkey = solana_pubkey::pubkey!("TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA");
const SYSTEM: Pubkey = solana_pubkey::pubkey!("11111111111111111111111111111111");
const EVALUATOR: Pubkey = solana_pubkey::pubkey!("9kSc8VXbUgRKwxcVaqBPnraZzE5eLT2cGP8bcqy7Kpb7");
pub const PROFILE_ID: &str = "p30-devnet-actions-2026-11-02-v1";
pub type Descriptor = BTreeMap<String, String>;
pub fn reviewed_descriptor() -> Descriptor {
    EXPECTED
        .iter()
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect()
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ActionKind {
    PostJournal,
    ReportFail,
    RequestAdvance,
    CancelPass,
    ConfirmPass,
    RejectPass,
    FinalizePass,
    TouchActivity,
    ReleaseAccount,
    ReconcileProduct,
    BeginHeartbeat,
    SettleClaims,
    FinalizeHeartbeat,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AccountRecord {
    pub address: Pubkey,
    pub owner: Pubkey,
    pub data: Vec<u8>,
}
#[derive(Clone, Debug)]
pub struct Snapshots {
    pub observed_slot: u64,
    pub chain_time: i64,
    pub trading: AccountRecord,
    pub wallet: AccountRecord,
    pub config: AccountRecord,
    pub ruleset: AccountRecord,
    pub registry: AccountRecord,
    pub vault: AccountRecord,
    pub trader_state: AccountRecord,
}
#[derive(Clone, Debug)]
pub struct ActionRequest {
    pub kind: ActionKind,
    pub batch_bytes: Vec<u8>,
    pub markets: Vec<u16>,
    pub reason: u8,
    pub claims: Vec<AccountRecord>,
}
impl ActionRequest {
    pub fn simple(kind: ActionKind) -> Self {
        Self {
            kind,
            batch_bytes: vec![],
            markets: vec![],
            reason: 0,
            claims: vec![],
        }
    }
}
#[derive(Clone, Debug)]
pub struct ActionPlan {
    pub instruction: Instruction,
    pub required_signer: Pubkey,
    pub compute_unit_limit: u32,
    pub observed_slot: u64,
}
#[derive(Clone, Debug)]
pub struct Context {
    base: p30_devnet::Context,
    trader: Pubkey,
    challenge_id: u64,
    size_s: u64,
}
struct State {
    account: TradingAccount,
    config: SectorConfig,
    _wallet: WalletProfile,
    _rules: RuleSet,
    registry: ProductRegistry,
    vault: VaultState,
    trader: TraderState,
}
fn bad<T>() -> Result<T, DecodeError> {
    Err(DecodeError::InvalidValue)
}
fn check(value: bool) -> Result<(), DecodeError> {
    if value {
        Ok(())
    } else {
        bad()
    }
}
fn payout(size: u64) -> Result<u64, DecodeError> {
    check(size > 0 && size <= i64::MAX as u64)?;
    let n = u128::from(size) * 800;
    check(n % 10000 == 0)?;
    u64::try_from(n / 10000).map_err(|_| DecodeError::InvalidValue)
}
fn pass_fields(a: &TradingAccount) -> Result<(), DecodeError> {
    check(
        a.flat == 1
            && i128::from(a.b) * 10000 >= i128::from(a.size_s) * 10800
            && (u128::from(a.size_s) * 280) % 10000 == 0
            && i128::from(a.q_tally) * 10000 <= i128::from(a.size_s) * 280,
    )
}
impl Context {
    pub fn new(
        desc: &Descriptor,
        base_desc: &p30_devnet::Descriptor,
        trader: Pubkey,
        challenge_id: u64,
        size_s: u64,
    ) -> Result<Self, DecodeError> {
        check(desc == &reviewed_descriptor())?;
        payout(size_s)?;
        Ok(Self {
            base: p30_devnet::Context::new(base_desc)?,
            trader,
            challenge_id,
            size_s,
        })
    }
    pub fn account_address(&self) -> Pubkey {
        self.base.trading_account(&self.trader, self.challenge_id).0
    }
    pub fn claim_address(&self, id: u64) -> (Pubkey, u8) {
        Pubkey::find_program_address(
            &[
                b"payout_claim",
                self.base
                    .trader_state(&self.trader, self.challenge_id)
                    .0
                    .as_ref(),
                &id.to_le_bytes(),
            ],
            &VAULT_PROGRAM_ID,
        )
    }
    fn state(&self, s: &Snapshots) -> Result<State, DecodeError> {
        check(s.observed_slot > 0 && s.chain_time >= 0)?;
        let a = &s.trading;
        let account = self
            .base
            .decode_trading_account(&a.address, &a.owner, &a.data)?;
        check(
            account.trader == self.trader
                && account.challenge_id == self.challenge_id
                && account.size_s == self.size_s
                && account.ruleset_version == 1,
        )?;
        let a = &s.wallet;
        let wallet = self
            .base
            .decode_wallet_profile(&a.address, &a.owner, &a.data)?;
        check(wallet.trader == self.trader)?;
        let a = &s.config;
        let config = self
            .base
            .decode_sector_config(&a.address, &a.owner, &a.data)?;
        check(config.evaluator == EVALUATOR && (86400..=518400).contains(&config.pass_delay_secs))?;
        let a = &s.ruleset;
        let rules = self.base.decode_ruleset(&a.address, &a.owner, &a.data)?;
        let a = &s.registry;
        let registry = self
            .base
            .decode_product_registry(&a.address, &a.owner, &a.data)?;
        let a = &s.vault;
        let vault = self
            .base
            .decode_vault_state(&a.address, &a.owner, &a.data)?;
        let a = &s.trader_state;
        let trader = self
            .base
            .decode_trader_state(&a.address, &a.owner, &a.data)?;
        check(
            trader.trader_wallet == self.trader
                && trader.challenge_id == self.challenge_id
                && trader.account_size == self.size_s,
        )?;
        Ok(State {
            account,
            config,
            _wallet: wallet,
            _rules: rules,
            registry,
            vault,
            trader,
        })
    }
    pub fn decode_claim(&self, r: &AccountRecord) -> Result<PayoutClaim, DecodeError> {
        if r.owner != VAULT_PROGRAM_ID {
            return Err(DecodeError::WrongOwner);
        }
        if r.data.len() != 138 {
            return Err(DecodeError::InvalidLength);
        }
        let mut reader = Reader::new(&r.data);
        if reader.array::<8>()? != CLAIM_DISC {
            return Err(DecodeError::InvalidDiscriminator);
        }
        let v = PayoutClaim::read(&mut reader)?;
        reader.finish()?;
        check(
            v.kind == 0
                && v.request_id > 0
                && v.trader_wallet == self.trader
                && v.product_program_id == LEV_PROGRAM_ID
                && v.trader_state == self.base.trader_state(&self.trader, self.challenge_id).0,
        )?;
        let p = self.claim_address(v.request_id);
        if r.address != p.0 {
            return Err(DecodeError::InvalidAddress);
        }
        if v.bump != p.1 {
            return Err(DecodeError::InvalidBump);
        }
        Ok(v)
    }
    pub fn decode_tally(&self, r: &AccountRecord) -> Result<(u64, u64), DecodeError> {
        if r.data.len() != 25 {
            return Err(DecodeError::InvalidLength);
        }
        if r.owner != LEV_PROGRAM_ID {
            return Err(DecodeError::WrongOwner);
        }
        if r.address != crate::vault::derive_payout_tally(&LEV_PROGRAM_ID).0 {
            return Err(DecodeError::InvalidAddress);
        }
        let mut rd = Reader::new(&r.data);
        if rd.array::<8>()? != *b"SL8TALLY" || rd.u8()? != 1 {
            return Err(DecodeError::InvalidDiscriminator);
        }
        let value = (rd.u64()?, rd.u64()?);
        rd.finish()?;
        Ok(value)
    }
    pub fn decode_btc_market(&self, r: &AccountRecord) -> Result<crate::Market, DecodeError> {
        if r.owner != LEV_PROGRAM_ID {
            return Err(DecodeError::WrongOwner);
        }
        if r.data.len() != 128 {
            return Err(DecodeError::InvalidLength);
        }
        let mut reader = Reader::new(&r.data);
        if reader.array::<8>()? != crate::extended_generated::MARKET_DISCRIMINATOR {
            return Err(DecodeError::InvalidDiscriminator);
        }
        let m = crate::extended_generated::read_market(&mut reader)?;
        reader.finish()?;
        let p = Pubkey::find_program_address(&[b"market", &0u16.to_le_bytes()], &LEV_PROGRAM_ID);
        check(
            r.address == p.0
                && m.bump == p.1
                && m.market_id == 0
                && m.class == 6
                && m.max_age_secs == 15
                && m.status <= 2
                && m.session_count <= 6
                && m.feed_id == BTC_FEED,
        )?;
        Ok(m)
    }
    pub fn prepare(
        &self,
        request: &ActionRequest,
        actor: Pubkey,
        s: &Snapshots,
        cu: u32,
    ) -> Result<ActionPlan, DecodeError> {
        use ActionKind::*;
        check(cu > 0 && cu <= 1400000)?;
        let st = self.state(s)?;
        let a = &st.account;
        let now = s.chain_time;
        let journal = matches!(request.kind, PostJournal | ReportFail);
        check(journal || request.batch_bytes.is_empty())?;
        check(journal || request.markets.is_empty())?;
        check(matches!(request.kind, ReportFail | RejectPass) || request.reason == 0)?;
        check(matches!(request.kind, SettleClaims) || request.claims.is_empty())?;
        let required = match request.kind {
            PostJournal | ReportFail | ConfirmPass | RejectPass | TouchActivity => EVALUATOR,
            RequestAdvance | CancelPass | ReleaseAccount => self.trader,
            _ => actor,
        };
        check(actor == required)?;
        let active = || check(a.status == 0 && a.held == 0);
        match request.kind {
            RequestAdvance => {
                active()?;
                pass_fields(a)?;
                check(st.config.paused == 0 && a.pass_pending == 0 && a.tight_on == 0)?;
            }
            ConfirmPass => {
                active()?;
                pass_fields(a)?;
                check(a.pass_pending == 1)?;
            }
            RejectPass => {
                active()?;
                check(a.pass_pending == 1 && request.reason <= 3)?;
            }
            CancelPass => {
                active()?;
                check(
                    a.pass_pending == 1
                        && now
                            .checked_sub(a.pass_requested_at)
                            .is_some_and(|v| v >= 3600),
                )?;
            }
            TouchActivity | ReleaseAccount => {
                check(a.status == 0)?;
            }
            FinalizePass => {
                active()?;
                pass_fields(a)?;
                check(
                    st.config.paused == 0
                        && a.pass_pending == 2
                        && a.phase >= 2
                        && st.registry.active,
                )?;
                check(
                    now >= a
                        .pass_proposed_at
                        .checked_add(i64::from(st.config.pass_delay_secs))
                        .ok_or(DecodeError::InvalidValue)?,
                )?;
                check(
                    st.trader.payout_count < st.registry.max_payout_count
                        && a.next_request_id
                            == st
                                .trader
                                .payout_count
                                .checked_add(1)
                                .ok_or(DecodeError::InvalidValue)?,
                )?;
                let base = if now
                    >= st
                        .config
                        .window_start
                        .checked_add(i64::from(st.config.window_secs))
                        .ok_or(DecodeError::InvalidValue)?
                {
                    0
                } else {
                    st.config.window_total
                };
                check(
                    base.checked_add(payout(self.size_s)?)
                        .is_some_and(|v| v <= st.config.max_payout_per_window),
                )?;
            }
            PostJournal | ReportFail => {
                active()?;
                check(
                    a.pass_pending == 0
                        && st.config.paused == 0
                        && request.batch_bytes.len() <= 8192
                        && request.markets.len() <= 8,
                )?;
                check(
                    request.markets.iter().all(|m| *m < 21)
                        && request.markets.windows(2).all(|p| p[0] < p[1]),
                )?;
                let batch = JournalBatch::decode(&request.batch_bytes)
                    .map_err(|_| DecodeError::InvalidValue)?;
                check(
                    batch.first_seq == a.seq.checked_add(1).ok_or(DecodeError::InvalidValue)?
                        && batch.prev_hash == a.journal_hash,
                )?;
                check(
                    batch
                        .events
                        .iter()
                        .filter(|e| matches!(e, JournalEvent::Meta { .. }))
                        .count()
                        == 1,
                )?;
                match batch.events.last() {
                    Some(JournalEvent::Meta {
                        time,
                        engine_version,
                        ..
                    }) => check(
                        *engine_version == 1
                            && *time >= a.last_batch_time
                            && *time <= now.checked_add(2).ok_or(DecodeError::InvalidValue)?,
                    )?,
                    _ => return bad(),
                }
                let mut fail = None;
                for event in &batch.events {
                    match event {
                        JournalEvent::Fill { market, .. }
                        | JournalEvent::Close { market, .. }
                        | JournalEvent::Fee { market, .. } => {
                            check(request.markets.contains(market))?
                        }
                        JournalEvent::Fail { reason, .. } => {
                            check(fail.is_none())?;
                            fail = Some(reason.as_u8());
                        }
                        _ => {}
                    }
                }
                if request.kind == ReportFail {
                    check(request.reason <= 1 && fail == Some(request.reason))?;
                } else {
                    check(fail.is_none())?;
                }
            }
            BeginHeartbeat => {
                check(!st.vault.cycle_active && st.vault.open_claims_count > 0)?;
                if st.vault.cycle_started_at != 0 {
                    check(
                        now >= st
                            .vault
                            .cycle_started_at
                            .checked_add(432000)
                            .ok_or(DecodeError::InvalidValue)?,
                    )?;
                }
            }
            SettleClaims => {
                check(
                    st.vault.cycle_active
                        && !request.claims.is_empty()
                        && request.claims.len() <= 6,
                )?;
                for (i, r) in request.claims.iter().enumerate() {
                    check(
                        !request.claims[..i]
                            .iter()
                            .any(|old| old.address == r.address),
                    )?;
                    let c = self.decode_claim(r)?;
                    check(
                        c.owed > 0
                            && c.created_in_cycle < st.vault.cycle_id
                            && c.last_settled_cycle != st.vault.cycle_id,
                    )?;
                }
            }
            FinalizeHeartbeat => check(
                st.vault.cycle_active
                    && st.vault.cycle_processed_count == st.vault.cycle_eligible_count,
            )?,
            ReconcileProduct => {}
        }
        let slots = BTreeMap::from([
            ("trader", self.trader),
            ("evaluator", EVALUATOR),
            ("payer", actor),
            ("caller", actor),
            ("trading_account", self.account_address()),
            ("config", self.base.config().0),
            ("ruleset", self.base.ruleset().0),
            ("wallet", self.base.wallet(&self.trader).0),
            ("sector_authority", self.base.sector_authority().0),
            ("vault_program", VAULT_PROGRAM_ID),
            ("product_registry", self.base.registry().0),
            (
                "vault_trader_state",
                self.base.trader_state(&self.trader, self.challenge_id).0,
            ),
            ("vault_state", self.base.vault_state().0),
            ("payout_claim", self.claim_address(a.next_request_id).0),
            (
                "payout_tally",
                crate::vault::derive_payout_tally(&LEV_PROGRAM_ID).0,
            ),
            ("system_program", SYSTEM),
            ("token_program", TOKEN),
            ("event_authority", self.base.event_authority().0),
            ("program", LEV_PROGRAM_ID),
            ("usdc_mint", USDC_MINT),
            ("usdt_mint", USDT_MINT),
            ("usdc_pool", USDC_POOL),
            ("usdt_pool", USDT_POOL),
        ]);
        let (is_lev, disc, metas) = spec(request.kind);
        let mut data = disc.to_vec();
        if journal {
            data.extend_from_slice(
                &u32::try_from(request.batch_bytes.len())
                    .map_err(|_| DecodeError::InvalidLength)?
                    .to_le_bytes(),
            );
            data.extend_from_slice(&request.batch_bytes);
        }
        if matches!(request.kind, ReportFail | RejectPass) {
            data.push(request.reason);
        }
        if request.kind == ReconcileProduct {
            data.extend_from_slice(LEV_PROGRAM_ID.as_ref());
        }
        let mut accounts = metas
            .iter()
            .map(|(name, signer, writable)| {
                Ok(AccountMeta {
                    pubkey: *slots.get(name).ok_or(DecodeError::InvalidValue)?,
                    is_signer: *signer,
                    is_writable: *writable,
                })
            })
            .collect::<Result<Vec<_>, DecodeError>>()?;
        if journal {
            accounts.extend(request.markets.iter().map(|m| {
                AccountMeta::new_readonly(
                    Pubkey::find_program_address(&[b"market", &m.to_le_bytes()], &LEV_PROGRAM_ID).0,
                    false,
                )
            }));
        }
        if request.kind == SettleClaims {
            for r in &request.claims {
                accounts.extend([
                    AccountMeta::new(r.address, false),
                    AccountMeta::new(self.base.token_account(&self.trader, TestMint::Usdc), false),
                    AccountMeta::new(self.base.token_account(&self.trader, TestMint::Usdt), false),
                ]);
            }
        }
        Ok(ActionPlan {
            instruction: Instruction {
                program_id: if is_lev {
                    LEV_PROGRAM_ID
                } else {
                    VAULT_PROGRAM_ID
                },
                accounts,
                data,
            },
            required_signer: actor,
            compute_unit_limit: cu,
            observed_slot: s.observed_slot,
        })
    }
    pub fn validate_instruction(
        &self,
        request: &ActionRequest,
        actor: Pubkey,
        s: &Snapshots,
        cu: u32,
        ix: &Instruction,
    ) -> Result<(), DecodeError> {
        check(self.prepare(request, actor, s, cu)?.instruction == *ix)
    }
    pub fn compile(
        &self,
        r: &ActionRequest,
        actor: Pubkey,
        s: &Snapshots,
        cu: u32,
        blockhash: [u8; 32],
        priority: Option<u64>,
    ) -> Result<UnsignedTransactionResult, TransactionBuildError> {
        let p = self
            .prepare(r, actor, s, cu)
            .map_err(|_| TransactionBuildError::InvalidInput)?;
        crate::transaction::compile_transaction(&UnsignedTransactionInput {
            fee_payer: actor,
            recent_blockhash: blockhash,
            instructions: vec![p.instruction],
            compute_unit_limit: cu,
            priority_fee_micro_lamports: priority,
            format: TransactionFormat::Legacy,
            lookup_tables: vec![],
        })
    }
    pub fn decode_queued_receipt(
        &self,
        program: &Pubkey,
        data: &[u8],
        phase: u8,
        request_id: u64,
    ) -> Result<QueuedClaim, DecodeError> {
        if program != &LEV_PROGRAM_ID {
            return Err(DecodeError::WrongOwner);
        }
        if data.len() != 98 {
            return Err(DecodeError::InvalidLength);
        }
        let mut r = Reader::new(data);
        if r.array::<8>()? != crate::generated::EVENT_CPI_TAG
            || r.array::<8>()? != [217, 131, 13, 241, 233, 18, 228, 15]
        {
            return Err(DecodeError::InvalidDiscriminator);
        }
        let v = crate::extended_generated::read_pass_finalized(&mut r)?;
        r.finish()?;
        check(
            (2..=5).contains(&phase)
                && request_id > 0
                && v.account == self.account_address()
                && v.phase == phase
                && v.request_id == request_id
                && v.amount == payout(self.size_s)?
                && v.to_phase == if phase == 5 { 0 } else { phase + 1 },
        )?;
        Ok(QueuedClaim {
            address: self.claim_address(request_id).0,
            request_id,
            amount: v.amount,
            phase,
            to_phase: v.to_phase,
            time: v.time,
        })
    }
}
const CLAIM_DISC: [u8; 8] = [237, 161, 204, 160, 41, 151, 227, 6];
const BTC_FEED: [u8; 32] = [
    201, 151, 6, 144, 203, 143, 132, 204, 242, 128, 21, 1, 136, 51, 170, 115, 202, 53, 102, 23,
    123, 82, 168, 90, 182, 241, 133, 147, 228, 95, 101, 200,
];
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QueuedClaim {
    pub address: Pubkey,
    pub request_id: u64,
    pub amount: u64,
    pub phase: u8,
    pub to_phase: u8,
    pub time: i64,
}
#[derive(Clone, Debug)]
pub struct ReceiptProvenance {
    pub signature: [u8; 64],
    pub slot: u64,
    pub block_time: i64,
    pub raw_transaction_sha256: [u8; 32],
    pub succeeded: bool,
    pub finalized: bool,
}
#[derive(Clone, Debug)]
pub struct TransferEvidence {
    pub instruction: Instruction,
    pub outer_index: u32,
    pub stack_height: u32,
}
#[derive(Clone, Debug)]
pub struct SettlementEvidence {
    pub provenance: ReceiptProvenance,
    pub outer_index: u32,
    pub caller: Pubkey,
    pub cycle_id: Option<u64>,
    pub queued: QueuedClaim,
    pub claim_before: Option<AccountRecord>,
    pub claim_after: Option<AccountRecord>,
    pub settle_instruction: Instruction,
    pub transfers: Vec<TransferEvidence>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SettlementOutcome {
    ProcessedUnpaid,
    Partial,
    ClosedPaid,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SettlementHistory {
    pub profile_id: &'static str,
    pub account: Pubkey,
    pub trader: Pubkey,
    pub claim: Pubkey,
    pub request_id: u64,
    pub cycle_id: Option<u64>,
    pub owed_before: u64,
    pub owed_after: u64,
    pub paid_usdc: u64,
    pub paid_usdt: u64,
    pub outcome: SettlementOutcome,
    pub signature: [u8; 64],
    pub slot: u64,
    pub block_time: i64,
    pub raw_transaction_sha256: [u8; 32],
    pub outer_index: u32,
}
impl SettlementHistory {
    /// Lossless JSON fields: decimal integers, lowercase hex evidence, explicit unknown cycle.
    pub fn to_transport(&self) -> BTreeMap<&'static str, Option<String>> {
        let hex = |b: &[u8]| b.iter().map(|v| format!("{v:02x}")).collect::<String>();
        let mut fields = BTreeMap::from([
            ("profileId", Some(self.profile_id.to_string())),
            ("account", Some(self.account.to_string())),
            ("trader", Some(self.trader.to_string())),
            ("claim", Some(self.claim.to_string())),
            ("requestId", Some(self.request_id.to_string())),
            ("cycleId", self.cycle_id.map(|v| v.to_string())),
            ("owedBefore", Some(self.owed_before.to_string())),
            ("owedAfter", Some(self.owed_after.to_string())),
            ("paidUsdc", Some(self.paid_usdc.to_string())),
            ("paidUsdt", Some(self.paid_usdt.to_string())),
            ("signature", Some(hex(&self.signature))),
            ("slot", Some(self.slot.to_string())),
            ("blockTime", Some(self.block_time.to_string())),
            (
                "rawTransactionSha256",
                Some(hex(&self.raw_transaction_sha256)),
            ),
            ("outerIndex", Some(self.outer_index.to_string())),
        ]);
        fields.insert("outcome", Some(format!("{:?}", self.outcome)));
        fields
    }
}
impl Context {
    /// Caller authenticates raw receipt, finality and complete inner-instruction association before mapping.
    pub fn map_settlement_history(
        &self,
        e: &SettlementEvidence,
    ) -> Result<SettlementHistory, DecodeError> {
        check(
            e.provenance.finalized
                && e.provenance.succeeded
                && e.provenance.slot > 0
                && e.provenance.block_time >= 0
                && e.provenance.signature.iter().any(|b| *b != 0)
                && e.provenance.raw_transaction_sha256.iter().any(|b| *b != 0)
                && e.cycle_id.is_none_or(|c| c > 0),
        )?;
        check(
            e.queued.address == self.claim_address(e.queued.request_id).0
                && e.queued.request_id > 0
                && e.queued.amount == payout(self.size_s)?
                && (2..=5).contains(&e.queued.phase)
                && e.queued.to_phase
                    == if e.queued.phase == 5 {
                        0
                    } else {
                        e.queued.phase + 1
                    },
        )?;
        check(e.queued.time >= 0 && e.queued.time <= e.provenance.block_time)?;
        let before = if let Some(r) = &e.claim_before {
            let c = self.decode_claim(r)?;
            let cycle = e.cycle_id.ok_or(DecodeError::InvalidValue)?;
            check(
                c.request_id == e.queued.request_id
                    && c.created_in_cycle < cycle
                    && c.last_settled_cycle != cycle,
            )?;
            c.owed
        } else {
            e.queued.amount
        };
        check(before > 0 && before <= e.queued.amount)?;
        let after = if let Some(r) = &e.claim_after {
            let c = self.decode_claim(r)?;
            let cycle = e.cycle_id.ok_or(DecodeError::InvalidValue)?;
            check(
                c.request_id == e.queued.request_id
                    && c.created_in_cycle < cycle
                    && c.last_settled_cycle == cycle
                    && c.owed > 0
                    && c.owed <= before,
            )?;
            if let Some(prior) = &e.claim_before {
                check(c.created_in_cycle == self.decode_claim(prior)?.created_in_cycle)?;
            }
            c.owed
        } else {
            0
        };
        let (_, disc, metas) = spec(ActionKind::SettleClaims);
        let slots = [
            e.caller,
            VAULT_STATE,
            USDC_MINT,
            USDT_MINT,
            USDC_POOL,
            USDT_POOL,
            TOKEN,
        ];
        let mut expected = metas
            .iter()
            .zip(slots)
            .map(|((_, s, w), k)| AccountMeta {
                pubkey: k,
                is_signer: *s,
                is_writable: *w,
            })
            .collect::<Vec<_>>();
        expected.extend([
            AccountMeta::new(e.queued.address, false),
            AccountMeta::new(self.base.token_account(&self.trader, TestMint::Usdc), false),
            AccountMeta::new(self.base.token_account(&self.trader, TestMint::Usdt), false),
        ]);
        check(
            e.settle_instruction
                == Instruction {
                    program_id: VAULT_PROGRAM_ID,
                    accounts: expected,
                    data: disc.to_vec(),
                }
                && e.transfers.len() <= 2,
        )?;
        let mut totals = [0u64; 2];
        for t in &e.transfers {
            check(
                t.outer_index == e.outer_index
                    && t.stack_height == 2
                    && t.instruction.program_id == TOKEN
                    && t.instruction.data.len() == 10
                    && t.instruction.data[0] == 12
                    && t.instruction.data[9] == 6
                    && t.instruction.accounts.len() == 4,
            )?;
            let keys = t
                .instruction
                .accounts
                .iter()
                .map(|m| m.pubkey)
                .collect::<Vec<_>>();
            let index = if keys[0] == USDC_POOL && keys[1] == USDC_MINT {
                0
            } else if keys[0] == USDT_POOL && keys[1] == USDT_MINT {
                1
            } else {
                return bad();
            };
            check(
                keys[2]
                    == self.base.token_account(
                        &self.trader,
                        if index == 0 {
                            TestMint::Usdc
                        } else {
                            TestMint::Usdt
                        },
                    )
                    && keys[3] == VAULT_STATE
                    && totals[index] == 0,
            )?;
            let amount = u64::from_le_bytes(
                t.instruction.data[1..9]
                    .try_into()
                    .map_err(|_| DecodeError::InvalidLength)?,
            );
            check(amount > 0)?;
            totals[index] = amount;
        }
        let paid = totals[0]
            .checked_add(totals[1])
            .ok_or(DecodeError::InvalidValue)?;
        check(paid == before - after)?;
        let outcome = if after == 0 {
            check(paid == before)?;
            SettlementOutcome::ClosedPaid
        } else if paid == 0 {
            SettlementOutcome::ProcessedUnpaid
        } else {
            SettlementOutcome::Partial
        };
        Ok(SettlementHistory {
            profile_id: PROFILE_ID,
            account: self.account_address(),
            trader: self.trader,
            claim: e.queued.address,
            request_id: e.queued.request_id,
            cycle_id: e.cycle_id,
            owed_before: before,
            owed_after: after,
            paid_usdc: totals[0],
            paid_usdt: totals[1],
            outcome,
            signature: e.provenance.signature,
            slot: e.provenance.slot,
            block_time: e.provenance.block_time,
            raw_transaction_sha256: e.provenance.raw_transaction_sha256,
            outer_index: e.outer_index,
        })
    }
}
