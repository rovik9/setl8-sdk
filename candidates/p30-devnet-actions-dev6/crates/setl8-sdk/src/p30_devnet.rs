//! Experimental, bounded P30 purchase/read context. No RPC, signing or continuing attestation.
use crate::bindings::Wire;
use crate::bindings_vault::{ProductRegistry, TraderState, VaultState};
use crate::extended_generated::{self as e, Opened, RuleSet, SectorConfig};
use crate::lifecycle_generated::{self as l, TradingAccount, WalletProfile};
use crate::p30_descriptor::*;
use crate::transaction::{
    TransactionBuildError, TransactionFormat, UnsignedTransactionInput, UnsignedTransactionResult,
};
use crate::wire::Reader;
use crate::{AccountMeta, DecodeError, Instruction, Pubkey, UnsignedInstructionPlan};
use std::collections::BTreeMap;

pub const PROFILE_ID: &str = "p30-devnet-2026-10-31-v1";
pub const COMPUTE_UNIT_LIMIT: u32 = 400_000;
const TOKEN: Pubkey = solana_pubkey::pubkey!("TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA");
const SYSTEM: Pubkey = solana_pubkey::pubkey!("11111111111111111111111111111111");
const BUDGET: Pubkey = solana_pubkey::pubkey!("ComputeBudget111111111111111111111111111111");
pub type Descriptor = BTreeMap<String, String>;

/// Returns the exact public descriptor, not proof that RPC or deployed state is fresh.
pub fn reviewed_descriptor() -> Descriptor {
    EXPECTED
        .iter()
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect()
}

#[derive(Clone, Copy, Debug)]
pub struct Context {
    _validated: (),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TestMint {
    Usdc,
    Usdt,
}
#[derive(Clone, Copy, Debug)]
pub struct PurchaseInput {
    pub trader: Pubkey,
    pub next_challenge_id: u64,
    pub tier_index: u8,
    pub mint: TestMint,
}
#[derive(Clone, Copy, Debug)]
pub struct ReceiptExpectation {
    pub purchase: PurchaseInput,
    /// Exact quote/snapshot value supplied by the caller, not calculated by the SDK.
    pub size_s: u64,
    pub genesis_hash: [u8; 32],
}

fn derive(seeds: &[&[u8]], program: &Pubkey) -> (Pubkey, u8) {
    Pubkey::find_program_address(seeds, program)
}
fn identity(address: &Pubkey, bump: u8, expected: (Pubkey, u8)) -> Result<(), DecodeError> {
    if address != &expected.0 {
        return Err(DecodeError::InvalidAddress);
    }
    if bump != expected.1 {
        return Err(DecodeError::InvalidBump);
    }
    Ok(())
}
fn header<'a>(
    address: &Pubkey,
    owner: &Pubkey,
    program: &Pubkey,
    data: &'a [u8],
    len: usize,
    name: &[u8; 8],
) -> Result<Reader<'a>, DecodeError> {
    let _ = address;
    if owner != program {
        return Err(DecodeError::WrongOwner);
    }
    if data.len() != len {
        return Err(DecodeError::InvalidLength);
    }
    let mut r = Reader::new(data);
    if r.array::<8>()? != *name {
        return Err(DecodeError::InvalidDiscriminator);
    }
    Ok(r)
}
impl Context {
    pub fn new(descriptor: &Descriptor) -> Result<Self, DecodeError> {
        if descriptor != &reviewed_descriptor() {
            return Err(DecodeError::InvalidValue);
        }
        let context = Self { _validated: () };
        if context.config().0 != CONFIG
            || context.ruleset().0 != RULESET
            || context.registry().0 != REGISTRY
            || context.vault_state().0 != VAULT_STATE
            || context.pool(TestMint::Usdc).0 != USDC_POOL
            || context.pool(TestMint::Usdt).0 != USDT_POOL
        {
            return Err(DecodeError::InvalidAddress);
        }
        Ok(context)
    }
    pub fn wallet(&self, trader: &Pubkey) -> (Pubkey, u8) {
        derive(&[b"wallet", trader.as_ref()], &LEV_PROGRAM_ID)
    }
    pub fn trading_account(&self, trader: &Pubkey, id: u64) -> (Pubkey, u8) {
        derive(
            &[b"acct", trader.as_ref(), &id.to_le_bytes()],
            &LEV_PROGRAM_ID,
        )
    }
    pub fn trader_state(&self, trader: &Pubkey, id: u64) -> (Pubkey, u8) {
        derive(
            &[
                b"trader_state",
                LEV_PROGRAM_ID.as_ref(),
                trader.as_ref(),
                &id.to_le_bytes(),
            ],
            &VAULT_PROGRAM_ID,
        )
    }
    pub fn config(&self) -> (Pubkey, u8) {
        derive(&[b"config"], &LEV_PROGRAM_ID)
    }
    pub fn ruleset(&self) -> (Pubkey, u8) {
        derive(&[b"ruleset", &1u16.to_le_bytes()], &LEV_PROGRAM_ID)
    }
    pub fn registry(&self) -> (Pubkey, u8) {
        derive(
            &[b"product_registry", LEV_PROGRAM_ID.as_ref()],
            &VAULT_PROGRAM_ID,
        )
    }
    pub fn vault_state(&self) -> (Pubkey, u8) {
        derive(
            &[
                b"vault_state",
                VAULT_ADMIN_A.as_ref(),
                VAULT_ADMIN_B.as_ref(),
            ],
            &VAULT_PROGRAM_ID,
        )
    }
    pub fn mint(&self, mint: TestMint) -> Pubkey {
        match mint {
            TestMint::Usdc => USDC_MINT,
            TestMint::Usdt => USDT_MINT,
        }
    }
    pub fn pool(&self, mint: TestMint) -> (Pubkey, u8) {
        derive(
            &[b"pool", VAULT_STATE.as_ref(), self.mint(mint).as_ref()],
            &VAULT_PROGRAM_ID,
        )
    }
    pub fn sector_authority(&self) -> (Pubkey, u8) {
        derive(&[b"setl8_sector_authority"], &LEV_PROGRAM_ID)
    }
    pub fn event_authority(&self) -> (Pubkey, u8) {
        derive(&[b"__event_authority"], &LEV_PROGRAM_ID)
    }
    pub fn token_account(&self, wallet: &Pubkey, mint: TestMint) -> Pubkey {
        crate::vault::derive_associated_token_account(wallet, &self.mint(mint)).0
    }
    pub fn build_open_account(&self, input: &PurchaseInput) -> Result<Instruction, DecodeError> {
        if input.tier_index >= 10 {
            return Err(DecodeError::InvalidValue);
        }
        let ro = AccountMeta::new_readonly;
        let rw = AccountMeta::new;
        Ok(Instruction {
            program_id: LEV_PROGRAM_ID,
            accounts: vec![
                rw(input.trader, true),
                rw(input.trader, true),
                ro(self.config().0, false),
                ro(self.ruleset().0, false),
                rw(self.wallet(&input.trader).0, false),
                rw(
                    self.trading_account(&input.trader, input.next_challenge_id)
                        .0,
                    false,
                ),
                ro(self.sector_authority().0, false),
                ro(VAULT_PROGRAM_ID, false),
                rw(self.registry().0, false),
                rw(
                    self.trader_state(&input.trader, input.next_challenge_id).0,
                    false,
                ),
                ro(self.vault_state().0, false),
                rw(self.token_account(&input.trader, input.mint), false),
                ro(self.mint(input.mint), false),
                rw(self.pool(input.mint).0, false),
                rw(self.token_account(&VAULT_SL8_WALLET, input.mint), false),
                rw(self.token_account(&FEE_WALLET, input.mint), false),
                ro(TOKEN, false),
                ro(SYSTEM, false),
                ro(self.event_authority().0, false),
                ro(LEV_PROGRAM_ID, false),
            ],
            data: [
                e::OPEN_ACCOUNT_DISCRIMINATOR.as_slice(),
                &[input.tier_index],
            ]
            .concat(),
        })
    }
    /// Exact instruction-level privileges; transaction-level union privileges can be stronger.
    pub fn validate_purchase_instruction(
        &self,
        input: &PurchaseInput,
        instruction: &Instruction,
    ) -> Result<(), DecodeError> {
        if *instruction != self.build_open_account(input)? {
            return Err(DecodeError::InvalidValue);
        }
        Ok(())
    }
    pub fn build_open_account_plan(
        &self,
        input: &PurchaseInput,
    ) -> Result<UnsignedInstructionPlan, DecodeError> {
        Ok(UnsignedInstructionPlan {
            instructions: vec![
                Instruction {
                    program_id: BUDGET,
                    accounts: vec![],
                    data: [&[2u8], COMPUTE_UNIT_LIMIT.to_le_bytes().as_slice()].concat(),
                },
                self.build_open_account(input)?,
            ],
            required_signers: vec![input.trader],
            compute_unit_limit: COMPUTE_UNIT_LIMIT,
        })
    }
    pub fn compile_purchase(
        &self,
        input: &PurchaseInput,
        blockhash: [u8; 32],
        priority_fee: Option<u64>,
    ) -> Result<UnsignedTransactionResult, TransactionBuildError> {
        let purchase = self
            .build_open_account(input)
            .map_err(|_| TransactionBuildError::InvalidInput)?;
        crate::transaction::compile_transaction(&UnsignedTransactionInput {
            fee_payer: input.trader,
            recent_blockhash: blockhash,
            instructions: vec![purchase],
            compute_unit_limit: COMPUTE_UNIT_LIMIT,
            priority_fee_micro_lamports: priority_fee,
            format: TransactionFormat::Legacy,
            lookup_tables: vec![],
        })
    }
    pub fn decode_wallet_profile(
        &self,
        address: &Pubkey,
        owner: &Pubkey,
        data: &[u8],
    ) -> Result<WalletProfile, DecodeError> {
        header(
            address,
            owner,
            &LEV_PROGRAM_ID,
            data,
            l::WALLET_PROFILE_LEN,
            &l::WALLET_PROFILE_DISCRIMINATOR,
        )?;
        let v = l::read_wallet_profile(data).map_err(|_| DecodeError::InvalidLength)?;
        identity(address, v.bump, self.wallet(&v.trader))?;
        if v.banned > 1 {
            return Err(DecodeError::InvalidValue);
        }
        Ok(v)
    }
    pub fn decode_trading_account(
        &self,
        address: &Pubkey,
        owner: &Pubkey,
        data: &[u8],
    ) -> Result<TradingAccount, DecodeError> {
        header(
            address,
            owner,
            &LEV_PROGRAM_ID,
            data,
            l::TRADING_ACCOUNT_LEN,
            &l::TRADING_ACCOUNT_DISCRIMINATOR,
        )?;
        let v = l::read_trading_account(data).map_err(|_| DecodeError::InvalidLength)?;
        identity(
            address,
            v.bump,
            self.trading_account(&v.trader, v.challenge_id),
        )?;
        if [v.latch, v.flat, v.tight_on, v.held].iter().any(|x| *x > 1)
            || v.status > 3
            || v.pass_pending > 3
            || !(1..=5).contains(&v.phase)
        {
            return Err(DecodeError::InvalidValue);
        }
        Ok(v)
    }
    pub fn decode_sector_config(
        &self,
        address: &Pubkey,
        owner: &Pubkey,
        data: &[u8],
    ) -> Result<SectorConfig, DecodeError> {
        let mut r = header(
            address,
            owner,
            &LEV_PROGRAM_ID,
            data,
            270,
            &e::SECTOR_CONFIG_DISCRIMINATOR,
        )?;
        let v = e::read_sector_config(&mut r)?;
        r.finish()?;
        identity(address, v.bump, self.config())?;
        if v.paused > 1
            || v.admin_a != LEV_ADMIN_A
            || v.admin_b != LEV_ADMIN_B
            || v.vault_program != VAULT_PROGRAM_ID
            || v.sl8_wallet != FEE_WALLET
            || v.current_ruleset != 1
        {
            return Err(DecodeError::InvalidValue);
        }
        Ok(v)
    }
    pub fn decode_ruleset(
        &self,
        address: &Pubkey,
        owner: &Pubkey,
        data: &[u8],
    ) -> Result<RuleSet, DecodeError> {
        let mut r = header(
            address,
            owner,
            &LEV_PROGRAM_ID,
            data,
            552,
            &e::RULE_SET_DISCRIMINATOR,
        )?;
        let v = e::read_rule_set(&mut r)?;
        r.finish()?;
        identity(address, v.bump, self.ruleset())?;
        if v.version != 1
            || v.tier_count == 0
            || v.tier_count > 10
            || v.ladder_len == 0
            || v.ladder_len > 5
        {
            return Err(DecodeError::InvalidValue);
        }
        Ok(v)
    }
    pub fn decode_product_registry(
        &self,
        address: &Pubkey,
        owner: &Pubkey,
        data: &[u8],
    ) -> Result<ProductRegistry, DecodeError> {
        let mut r = header(
            address,
            owner,
            &VAULT_PROGRAM_ID,
            data,
            621,
            &[111, 200, 47, 24, 234, 152, 75, 133],
        )?;
        let v = ProductRegistry::read(&mut r)?;
        identity(address, v.bump, self.registry())?;
        if v.product_program_id != LEV_PROGRAM_ID
            || v.reset_price_bps.len() > 8
            || v.pause_reason > 2
        {
            return Err(DecodeError::InvalidValue);
        }
        // Fixed allocation has arbitrary trailing padding, as in the accepted source reader.
        Ok(v)
    }
    pub fn decode_trader_state(
        &self,
        address: &Pubkey,
        owner: &Pubkey,
        data: &[u8],
    ) -> Result<TraderState, DecodeError> {
        let mut r = header(
            address,
            owner,
            &VAULT_PROGRAM_ID,
            data,
            115,
            &[124, 33, 101, 17, 158, 79, 26, 140],
        )?;
        let v = TraderState::read(&mut r)?;
        r.finish()?;
        if v.product_program_id != LEV_PROGRAM_ID {
            return Err(DecodeError::InvalidValue);
        }
        identity(
            address,
            v.bump,
            self.trader_state(&v.trader_wallet, v.challenge_id),
        )?;
        Ok(v)
    }
    pub fn decode_vault_state(
        &self,
        address: &Pubkey,
        owner: &Pubkey,
        data: &[u8],
    ) -> Result<VaultState, DecodeError> {
        let mut r = header(
            address,
            owner,
            &VAULT_PROGRAM_ID,
            data,
            290,
            &e::VAULT_STATE_DISCRIMINATOR,
        )?;
        let v = VaultState::read(&mut r)?;
        r.finish()?;
        identity(address, v.bump, self.vault_state())?;
        if v.usdc_mint != USDC_MINT
            || v.usdt_mint != USDT_MINT
            || v.usdc_pool != USDC_POOL
            || v.usdt_pool != USDT_POOL
            || v.sl8_wallet != VAULT_SL8_WALLET
        {
            return Err(DecodeError::InvalidValue);
        }
        Ok(v)
    }
    /// Caller authenticates transaction success/finality and the inner instruction's origin.
    pub fn decode_opened_receipt(
        &self,
        program: &Pubkey,
        data: &[u8],
        expected: &ReceiptExpectation,
    ) -> Result<Opened, DecodeError> {
        if program != &LEV_PROGRAM_ID {
            return Err(DecodeError::WrongOwner);
        }
        if data.len() != 140 {
            return Err(DecodeError::InvalidLength);
        }
        let mut r = Reader::new(data);
        if r.array::<8>()? != crate::generated::EVENT_CPI_TAG
            || r.array::<8>()? != [166, 172, 97, 9, 77, 76, 189, 109]
        {
            return Err(DecodeError::InvalidDiscriminator);
        }
        let v = e::read_opened(&mut r)?;
        r.finish()?;
        self.build_open_account(&expected.purchase)?;
        if v.account
            != self
                .trading_account(
                    &expected.purchase.trader,
                    expected.purchase.next_challenge_id,
                )
                .0
            || v.trader != expected.purchase.trader
            || v.challenge_id != expected.purchase.next_challenge_id
            || v.tier_index != expected.purchase.tier_index
            || v.phase != 1
            || v.ruleset_version != 1
            || v.size_s != expected.size_s
            || v.genesis_hash != expected.genesis_hash
        {
            return Err(DecodeError::InvalidValue);
        }
        Ok(v)
    }
}
