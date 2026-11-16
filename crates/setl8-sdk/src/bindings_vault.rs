use crate::bindings::{validate_options, BindingOptions, Wire, Writer};
use crate::wire::Reader;
use crate::{AccountMeta, DecodeError, DevelopmentConfig, Instruction, Pubkey};
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BondCapTracker {
    pub depositor: Pubkey,
    pub open_principal_total: u64,
    pub next_deposit_index: u64,
    pub bump: u8,
}
impl Wire for BondCapTracker {
    fn read(reader: &mut Reader<'_>) -> Result<Self, DecodeError> {
        Ok(Self {
            depositor: reader.pubkey()?,
            open_principal_total: reader.u64()?,
            next_deposit_index: reader.u64()?,
            bump: reader.u8()?,
        })
    }
    fn write(&self, writer: &mut Writer) -> Result<(), DecodeError> {
        writer.pubkey(self.depositor);
        writer.u64(self.open_principal_total);
        writer.u64(self.next_deposit_index);
        writer.u8(self.bump);
        Ok(())
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BondPosition {
    pub depositor: Pubkey,
    pub deposit_index: u64,
    pub mint: Pubkey,
    pub principal: u64,
    pub term: BondTerm,
    pub interest_bps: u16,
    pub created_at: i64,
    pub bump: u8,
}
impl Wire for BondPosition {
    fn read(reader: &mut Reader<'_>) -> Result<Self, DecodeError> {
        Ok(Self {
            depositor: reader.pubkey()?,
            deposit_index: reader.u64()?,
            mint: reader.pubkey()?,
            principal: reader.u64()?,
            term: BondTerm::read(reader)?,
            interest_bps: reader.u16()?,
            created_at: reader.i64()?,
            bump: reader.u8()?,
        })
    }
    fn write(&self, writer: &mut Writer) -> Result<(), DecodeError> {
        writer.pubkey(self.depositor);
        writer.u64(self.deposit_index);
        writer.pubkey(self.mint);
        writer.u64(self.principal);
        (self.term).write(writer)?;
        writer.u16(self.interest_bps);
        writer.i64(self.created_at);
        writer.u8(self.bump);
        Ok(())
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BondTerm {
    SixMonths,
    NineMonths,
}
impl Wire for BondTerm {
    fn read(reader: &mut Reader<'_>) -> Result<Self, DecodeError> {
        match reader.u8()? {
            0 => Ok(Self::SixMonths),
            1 => Ok(Self::NineMonths),
            _ => Err(DecodeError::InvalidValue),
        }
    }
    fn write(&self, writer: &mut Writer) -> Result<(), DecodeError> {
        writer.u8(match self {
            Self::SixMonths => 0,
            Self::NineMonths => 1,
        });
        Ok(())
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChallengeSize {
    pub size: u64,
    pub cost: u64,
}
impl Wire for ChallengeSize {
    fn read(reader: &mut Reader<'_>) -> Result<Self, DecodeError> {
        Ok(Self {
            size: reader.u64()?,
            cost: reader.u64()?,
        })
    }
    fn write(&self, writer: &mut Writer) -> Result<(), DecodeError> {
        writer.u64(self.size);
        writer.u64(self.cost);
        Ok(())
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PayoutClaim {
    pub trader_wallet: Pubkey,
    pub trader_state: Pubkey,
    pub product_program_id: Pubkey,
    pub request_id: u64,
    pub owed: u64,
    pub created_in_cycle: u64,
    pub last_settled_cycle: u64,
    pub kind: u8,
    pub bump: u8,
}
impl Wire for PayoutClaim {
    fn read(reader: &mut Reader<'_>) -> Result<Self, DecodeError> {
        Ok(Self {
            trader_wallet: reader.pubkey()?,
            trader_state: reader.pubkey()?,
            product_program_id: reader.pubkey()?,
            request_id: reader.u64()?,
            owed: reader.u64()?,
            created_in_cycle: reader.u64()?,
            last_settled_cycle: reader.u64()?,
            kind: reader.u8()?,
            bump: reader.u8()?,
        })
    }
    fn write(&self, writer: &mut Writer) -> Result<(), DecodeError> {
        writer.pubkey(self.trader_wallet);
        writer.pubkey(self.trader_state);
        writer.pubkey(self.product_program_id);
        writer.u64(self.request_id);
        writer.u64(self.owed);
        writer.u64(self.created_in_cycle);
        writer.u64(self.last_settled_cycle);
        writer.u8(self.kind);
        writer.u8(self.bump);
        Ok(())
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PoolSide {
    Usdc,
    Usdt,
}
impl Wire for PoolSide {
    fn read(reader: &mut Reader<'_>) -> Result<Self, DecodeError> {
        match reader.u8()? {
            0 => Ok(Self::Usdc),
            1 => Ok(Self::Usdt),
            _ => Err(DecodeError::InvalidValue),
        }
    }
    fn write(&self, writer: &mut Writer) -> Result<(), DecodeError> {
        writer.u8(match self {
            Self::Usdc => 0,
            Self::Usdt => 1,
        });
        Ok(())
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProductRegistry {
    pub product_program_id: Pubkey,
    pub challenge_sizes: Vec<ChallengeSize>,
    pub fee_split_bps: u16,
    pub max_payout_count: u64,
    pub active: bool,
    pub total_requests_emitted: u64,
    pub reset_price_bps: Vec<u16>,
    pub pause_reason: u8,
    pub paused_since: i64,
    pub total_paused_secs: i64,
    pub total_requested_amount: u64,
    pub bump: u8,
}
impl Wire for ProductRegistry {
    fn read(reader: &mut Reader<'_>) -> Result<Self, DecodeError> {
        Ok(Self {
            product_program_id: reader.pubkey()?,
            challenge_sizes: reader.vector(ChallengeSize::read)?,
            fee_split_bps: reader.u16()?,
            max_payout_count: reader.u64()?,
            active: reader.bool()?,
            total_requests_emitted: reader.u64()?,
            reset_price_bps: reader.vector(Reader::u16)?,
            pause_reason: reader.u8()?,
            paused_since: reader.i64()?,
            total_paused_secs: reader.i64()?,
            total_requested_amount: reader.u64()?,
            bump: reader.u8()?,
        })
    }
    fn write(&self, writer: &mut Writer) -> Result<(), DecodeError> {
        writer.pubkey(self.product_program_id);
        writer.count(self.challenge_sizes.len())?;
        for item in &self.challenge_sizes {
            (*item).write(writer)?;
        }
        writer.u16(self.fee_split_bps);
        writer.u64(self.max_payout_count);
        writer.bool(self.active);
        writer.u64(self.total_requests_emitted);
        writer.count(self.reset_price_bps.len())?;
        for item in &self.reset_price_bps {
            writer.u16(*item);
        }
        writer.u8(self.pause_reason);
        writer.i64(self.paused_since);
        writer.i64(self.total_paused_secs);
        writer.u64(self.total_requested_amount);
        writer.u8(self.bump);
        Ok(())
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TraderState {
    pub trader_wallet: Pubkey,
    pub product_program_id: Pubkey,
    pub challenge_id: u64,
    pub account_size: u64,
    pub payout_count: u64,
    pub status: TraderStatus,
    pub last_activity_timestamp: i64,
    pub paused_secs_snapshot: i64,
    pub reset_used: bool,
    pub bump: u8,
}
impl Wire for TraderState {
    fn read(reader: &mut Reader<'_>) -> Result<Self, DecodeError> {
        Ok(Self {
            trader_wallet: reader.pubkey()?,
            product_program_id: reader.pubkey()?,
            challenge_id: reader.u64()?,
            account_size: reader.u64()?,
            payout_count: reader.u64()?,
            status: TraderStatus::read(reader)?,
            last_activity_timestamp: reader.i64()?,
            paused_secs_snapshot: reader.i64()?,
            reset_used: reader.bool()?,
            bump: reader.u8()?,
        })
    }
    fn write(&self, writer: &mut Writer) -> Result<(), DecodeError> {
        writer.pubkey(self.trader_wallet);
        writer.pubkey(self.product_program_id);
        writer.u64(self.challenge_id);
        writer.u64(self.account_size);
        writer.u64(self.payout_count);
        (self.status).write(writer)?;
        writer.i64(self.last_activity_timestamp);
        writer.i64(self.paused_secs_snapshot);
        writer.bool(self.reset_used);
        writer.u8(self.bump);
        Ok(())
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TraderStatus {
    Active,
    Graduated,
    Failed,
    Abandoned,
}
impl Wire for TraderStatus {
    fn read(reader: &mut Reader<'_>) -> Result<Self, DecodeError> {
        match reader.u8()? {
            0 => Ok(Self::Active),
            1 => Ok(Self::Graduated),
            2 => Ok(Self::Failed),
            3 => Ok(Self::Abandoned),
            _ => Err(DecodeError::InvalidValue),
        }
    }
    fn write(&self, writer: &mut Writer) -> Result<(), DecodeError> {
        writer.u8(match self {
            Self::Active => 0,
            Self::Graduated => 1,
            Self::Failed => 2,
            Self::Abandoned => 3,
        });
        Ok(())
    }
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
impl Wire for VaultState {
    fn read(reader: &mut Reader<'_>) -> Result<Self, DecodeError> {
        Ok(Self {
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
    fn write(&self, writer: &mut Writer) -> Result<(), DecodeError> {
        writer.pubkey(self.usdc_mint);
        writer.pubkey(self.usdt_mint);
        writer.pubkey(self.usdc_pool);
        writer.pubkey(self.usdt_pool);
        writer.pubkey(self.sl8_wallet);
        writer.u64(self.usdc_floor);
        writer.u64(self.usdt_floor);
        writer.i64(self.floor_updated_at);
        writer.u64(self.open_claims_count);
        writer.u64(self.open_claims_total);
        writer.u64(self.marketing_withdrawn_usdc);
        writer.u64(self.marketing_withdrawn_usdt);
        writer.u64(self.bond_principal_open_total);
        writer.u64(self.bond_withdrawal_fees_retained);
        writer.u64(self.cycle_id);
        writer.i64(self.cycle_started_at);
        writer.bool(self.cycle_active);
        writer.u64(self.cycle_owed_snapshot);
        writer.u64(self.cycle_available_snapshot);
        writer.u64(self.cycle_eligible_count);
        writer.u64(self.cycle_processed_count);
        writer.u8(self.bump);
        Ok(())
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AdminWithdrawMarketingFundsInstructionArgs {
    pub pool: PoolSide,
    pub amount: u64,
}
impl Wire for AdminWithdrawMarketingFundsInstructionArgs {
    fn read(reader: &mut Reader<'_>) -> Result<Self, DecodeError> {
        Ok(Self {
            pool: PoolSide::read(reader)?,
            amount: reader.u64()?,
        })
    }
    fn write(&self, writer: &mut Writer) -> Result<(), DecodeError> {
        (self.pool).write(writer)?;
        writer.u64(self.amount);
        Ok(())
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AdminWithdrawMarketingFundsAccounts {
    pub sl8_admin: Pubkey,
    pub rov_admin: Pubkey,
    pub vault_state: Pubkey,
    pub mint: Pubkey,
    pub pool_token_account: Pubkey,
    pub sl8_token_account: Pubkey,
    pub token_program: Pubkey,
}
pub fn build_admin_withdraw_marketing_funds_instruction(
    config: &DevelopmentConfig,
    accounts: &AdminWithdrawMarketingFundsAccounts,
    args: &AdminWithdrawMarketingFundsInstructionArgs,
    options: &BindingOptions,
) -> Result<Instruction, DecodeError> {
    validate_options("vault", "admin_withdraw_marketing_funds", options)?;
    if accounts.rov_admin != solana_pubkey::pubkey!("RovSQZxURnNgNkf7WkzRJTnhSBuN6tdfG2CQxp3rzKZ") {
        return Err(DecodeError::InvalidAddress);
    }
    if accounts.token_program
        != solana_pubkey::pubkey!("TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA")
    {
        return Err(DecodeError::InvalidAddress);
    }
    let mut writer = Writer::new();
    writer.raw(&[149, 0, 251, 20, 103, 248, 17, 186]);
    args.write(&mut writer)?;
    let mut metas = vec![
        AccountMeta {
            pubkey: accounts.sl8_admin,
            is_signer: true,
            is_writable: false,
        },
        AccountMeta {
            pubkey: accounts.rov_admin,
            is_signer: true,
            is_writable: false,
        },
        AccountMeta {
            pubkey: accounts.vault_state,
            is_signer: false,
            is_writable: true,
        },
        AccountMeta {
            pubkey: accounts.mint,
            is_signer: false,
            is_writable: false,
        },
        AccountMeta {
            pubkey: accounts.pool_token_account,
            is_signer: false,
            is_writable: true,
        },
        AccountMeta {
            pubkey: accounts.sl8_token_account,
            is_signer: false,
            is_writable: true,
        },
        AccountMeta {
            pubkey: accounts.token_program,
            is_signer: false,
            is_writable: false,
        },
    ];
    metas.extend_from_slice(&options.remaining_accounts);
    Ok(Instruction {
        program_id: *config.vault_program_id(),
        accounts: metas,
        data: writer.finish(),
    })
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BeginHeartbeatInstructionArgs {}
impl Wire for BeginHeartbeatInstructionArgs {
    fn read(_reader: &mut Reader<'_>) -> Result<Self, DecodeError> {
        Ok(Self {})
    }
    fn write(&self, _writer: &mut Writer) -> Result<(), DecodeError> {
        Ok(())
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BeginHeartbeatAccounts {
    pub caller: Pubkey,
    pub vault_state: Pubkey,
    pub usdc_pool: Pubkey,
    pub usdt_pool: Pubkey,
}
pub fn build_begin_heartbeat_instruction(
    config: &DevelopmentConfig,
    accounts: &BeginHeartbeatAccounts,
    args: &BeginHeartbeatInstructionArgs,
    options: &BindingOptions,
) -> Result<Instruction, DecodeError> {
    validate_options("vault", "begin_heartbeat", options)?;
    let mut writer = Writer::new();
    writer.raw(&[38, 124, 157, 86, 152, 121, 160, 149]);
    args.write(&mut writer)?;
    let mut metas = vec![
        AccountMeta {
            pubkey: accounts.caller,
            is_signer: true,
            is_writable: false,
        },
        AccountMeta {
            pubkey: accounts.vault_state,
            is_signer: false,
            is_writable: true,
        },
        AccountMeta {
            pubkey: accounts.usdc_pool,
            is_signer: false,
            is_writable: false,
        },
        AccountMeta {
            pubkey: accounts.usdt_pool,
            is_signer: false,
            is_writable: false,
        },
    ];
    metas.extend_from_slice(&options.remaining_accounts);
    Ok(Instruction {
        program_id: *config.vault_program_id(),
        accounts: metas,
        data: writer.finish(),
    })
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DepositBondInstructionArgs {
    pub deposit_index: u64,
    pub principal: u64,
    pub term: BondTerm,
}
impl Wire for DepositBondInstructionArgs {
    fn read(reader: &mut Reader<'_>) -> Result<Self, DecodeError> {
        Ok(Self {
            deposit_index: reader.u64()?,
            principal: reader.u64()?,
            term: BondTerm::read(reader)?,
        })
    }
    fn write(&self, writer: &mut Writer) -> Result<(), DecodeError> {
        writer.u64(self.deposit_index);
        writer.u64(self.principal);
        (self.term).write(writer)?;
        Ok(())
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DepositBondAccounts {
    pub depositor: Pubkey,
    pub vault_state: Pubkey,
    pub depositor_token_account: Pubkey,
    pub mint: Pubkey,
    pub pool_token_account: Pubkey,
    pub sl8_token_account: Pubkey,
    pub bond_position: Pubkey,
    pub bond_cap_tracker: Pubkey,
    pub token_program: Pubkey,
    pub system_program: Pubkey,
}
pub fn build_deposit_bond_instruction(
    config: &DevelopmentConfig,
    accounts: &DepositBondAccounts,
    args: &DepositBondInstructionArgs,
    options: &BindingOptions,
) -> Result<Instruction, DecodeError> {
    validate_options("vault", "deposit_bond", options)?;
    if accounts.token_program
        != solana_pubkey::pubkey!("TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA")
    {
        return Err(DecodeError::InvalidAddress);
    }
    if accounts.system_program != solana_pubkey::pubkey!("11111111111111111111111111111111") {
        return Err(DecodeError::InvalidAddress);
    }
    let mut writer = Writer::new();
    writer.raw(&[120, 89, 18, 253, 112, 125, 87, 255]);
    args.write(&mut writer)?;
    let mut metas = vec![
        AccountMeta {
            pubkey: accounts.depositor,
            is_signer: true,
            is_writable: true,
        },
        AccountMeta {
            pubkey: accounts.vault_state,
            is_signer: false,
            is_writable: true,
        },
        AccountMeta {
            pubkey: accounts.depositor_token_account,
            is_signer: false,
            is_writable: true,
        },
        AccountMeta {
            pubkey: accounts.mint,
            is_signer: false,
            is_writable: false,
        },
        AccountMeta {
            pubkey: accounts.pool_token_account,
            is_signer: false,
            is_writable: true,
        },
        AccountMeta {
            pubkey: accounts.sl8_token_account,
            is_signer: false,
            is_writable: true,
        },
        AccountMeta {
            pubkey: accounts.bond_position,
            is_signer: false,
            is_writable: true,
        },
        AccountMeta {
            pubkey: accounts.bond_cap_tracker,
            is_signer: false,
            is_writable: true,
        },
        AccountMeta {
            pubkey: accounts.token_program,
            is_signer: false,
            is_writable: false,
        },
        AccountMeta {
            pubkey: accounts.system_program,
            is_signer: false,
            is_writable: false,
        },
    ];
    metas.extend_from_slice(&options.remaining_accounts);
    Ok(Instruction {
        program_id: *config.vault_program_id(),
        accounts: metas,
        data: writer.finish(),
    })
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DepositFeeInstructionArgs {
    pub amount: u64,
    pub product_program_id: Pubkey,
    pub challenge_id: u64,
    pub trader_wallet: Pubkey,
    pub account_size: u64,
}
impl Wire for DepositFeeInstructionArgs {
    fn read(reader: &mut Reader<'_>) -> Result<Self, DecodeError> {
        Ok(Self {
            amount: reader.u64()?,
            product_program_id: reader.pubkey()?,
            challenge_id: reader.u64()?,
            trader_wallet: reader.pubkey()?,
            account_size: reader.u64()?,
        })
    }
    fn write(&self, writer: &mut Writer) -> Result<(), DecodeError> {
        writer.u64(self.amount);
        writer.pubkey(self.product_program_id);
        writer.u64(self.challenge_id);
        writer.pubkey(self.trader_wallet);
        writer.u64(self.account_size);
        Ok(())
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DepositFeeAccounts {
    pub sector_authority: Pubkey,
    pub product_registry: Pubkey,
    pub trader_state: Pubkey,
    pub payer: Pubkey,
    pub system_program: Pubkey,
    pub vault_state: Pubkey,
    pub trader: Pubkey,
    pub trader_token_account: Pubkey,
    pub mint: Pubkey,
    pub pool_token_account: Pubkey,
    pub sl8_token_account: Pubkey,
    pub token_program: Pubkey,
}
pub fn build_deposit_fee_instruction(
    config: &DevelopmentConfig,
    accounts: &DepositFeeAccounts,
    args: &DepositFeeInstructionArgs,
    options: &BindingOptions,
) -> Result<Instruction, DecodeError> {
    validate_options("vault", "deposit_fee", options)?;
    if accounts.system_program != solana_pubkey::pubkey!("11111111111111111111111111111111") {
        return Err(DecodeError::InvalidAddress);
    }
    if accounts.token_program
        != solana_pubkey::pubkey!("TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA")
    {
        return Err(DecodeError::InvalidAddress);
    }
    let mut writer = Writer::new();
    writer.raw(&[11, 51, 105, 140, 198, 229, 7, 77]);
    args.write(&mut writer)?;
    let mut metas = vec![
        AccountMeta {
            pubkey: accounts.sector_authority,
            is_signer: true,
            is_writable: false,
        },
        AccountMeta {
            pubkey: accounts.product_registry,
            is_signer: false,
            is_writable: true,
        },
        AccountMeta {
            pubkey: accounts.trader_state,
            is_signer: false,
            is_writable: true,
        },
        AccountMeta {
            pubkey: accounts.payer,
            is_signer: true,
            is_writable: true,
        },
        AccountMeta {
            pubkey: accounts.system_program,
            is_signer: false,
            is_writable: false,
        },
        AccountMeta {
            pubkey: accounts.vault_state,
            is_signer: false,
            is_writable: false,
        },
        AccountMeta {
            pubkey: accounts.trader,
            is_signer: true,
            is_writable: false,
        },
        AccountMeta {
            pubkey: accounts.trader_token_account,
            is_signer: false,
            is_writable: true,
        },
        AccountMeta {
            pubkey: accounts.mint,
            is_signer: false,
            is_writable: false,
        },
        AccountMeta {
            pubkey: accounts.pool_token_account,
            is_signer: false,
            is_writable: true,
        },
        AccountMeta {
            pubkey: accounts.sl8_token_account,
            is_signer: false,
            is_writable: true,
        },
        AccountMeta {
            pubkey: accounts.token_program,
            is_signer: false,
            is_writable: false,
        },
    ];
    metas.extend_from_slice(&options.remaining_accounts);
    Ok(Instruction {
        program_id: *config.vault_program_id(),
        accounts: metas,
        data: writer.finish(),
    })
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DepositResetInstructionArgs {
    pub amount: u64,
    pub trader_wallet: Pubkey,
    pub product_program_id: Pubkey,
    pub prev_challenge_id: u64,
    pub new_challenge_id: u64,
    pub reset_phase: u8,
}
impl Wire for DepositResetInstructionArgs {
    fn read(reader: &mut Reader<'_>) -> Result<Self, DecodeError> {
        Ok(Self {
            amount: reader.u64()?,
            trader_wallet: reader.pubkey()?,
            product_program_id: reader.pubkey()?,
            prev_challenge_id: reader.u64()?,
            new_challenge_id: reader.u64()?,
            reset_phase: reader.u8()?,
        })
    }
    fn write(&self, writer: &mut Writer) -> Result<(), DecodeError> {
        writer.u64(self.amount);
        writer.pubkey(self.trader_wallet);
        writer.pubkey(self.product_program_id);
        writer.u64(self.prev_challenge_id);
        writer.u64(self.new_challenge_id);
        writer.u8(self.reset_phase);
        Ok(())
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DepositResetAccounts {
    pub sector_authority: Pubkey,
    pub product_registry: Pubkey,
    pub prev_trader_state: Pubkey,
    pub new_trader_state: Pubkey,
    pub payer: Pubkey,
    pub system_program: Pubkey,
    pub vault_state: Pubkey,
    pub trader: Pubkey,
    pub trader_token_account: Pubkey,
    pub mint: Pubkey,
    pub pool_token_account: Pubkey,
    pub sl8_token_account: Pubkey,
    pub token_program: Pubkey,
}
pub fn build_deposit_reset_instruction(
    config: &DevelopmentConfig,
    accounts: &DepositResetAccounts,
    args: &DepositResetInstructionArgs,
    options: &BindingOptions,
) -> Result<Instruction, DecodeError> {
    validate_options("vault", "deposit_reset", options)?;
    if accounts.system_program != solana_pubkey::pubkey!("11111111111111111111111111111111") {
        return Err(DecodeError::InvalidAddress);
    }
    if accounts.token_program
        != solana_pubkey::pubkey!("TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA")
    {
        return Err(DecodeError::InvalidAddress);
    }
    let mut writer = Writer::new();
    writer.raw(&[25, 27, 129, 85, 180, 120, 189, 155]);
    args.write(&mut writer)?;
    let mut metas = vec![
        AccountMeta {
            pubkey: accounts.sector_authority,
            is_signer: true,
            is_writable: false,
        },
        AccountMeta {
            pubkey: accounts.product_registry,
            is_signer: false,
            is_writable: true,
        },
        AccountMeta {
            pubkey: accounts.prev_trader_state,
            is_signer: false,
            is_writable: true,
        },
        AccountMeta {
            pubkey: accounts.new_trader_state,
            is_signer: false,
            is_writable: true,
        },
        AccountMeta {
            pubkey: accounts.payer,
            is_signer: true,
            is_writable: true,
        },
        AccountMeta {
            pubkey: accounts.system_program,
            is_signer: false,
            is_writable: false,
        },
        AccountMeta {
            pubkey: accounts.vault_state,
            is_signer: false,
            is_writable: false,
        },
        AccountMeta {
            pubkey: accounts.trader,
            is_signer: true,
            is_writable: false,
        },
        AccountMeta {
            pubkey: accounts.trader_token_account,
            is_signer: false,
            is_writable: true,
        },
        AccountMeta {
            pubkey: accounts.mint,
            is_signer: false,
            is_writable: false,
        },
        AccountMeta {
            pubkey: accounts.pool_token_account,
            is_signer: false,
            is_writable: true,
        },
        AccountMeta {
            pubkey: accounts.sl8_token_account,
            is_signer: false,
            is_writable: true,
        },
        AccountMeta {
            pubkey: accounts.token_program,
            is_signer: false,
            is_writable: false,
        },
    ];
    metas.extend_from_slice(&options.remaining_accounts);
    Ok(Instruction {
        program_id: *config.vault_program_id(),
        accounts: metas,
        data: writer.finish(),
    })
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FinalizeHeartbeatInstructionArgs {}
impl Wire for FinalizeHeartbeatInstructionArgs {
    fn read(_reader: &mut Reader<'_>) -> Result<Self, DecodeError> {
        Ok(Self {})
    }
    fn write(&self, _writer: &mut Writer) -> Result<(), DecodeError> {
        Ok(())
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FinalizeHeartbeatAccounts {
    pub caller: Pubkey,
    pub vault_state: Pubkey,
    pub usdc_pool: Pubkey,
    pub usdt_pool: Pubkey,
}
pub fn build_finalize_heartbeat_instruction(
    config: &DevelopmentConfig,
    accounts: &FinalizeHeartbeatAccounts,
    args: &FinalizeHeartbeatInstructionArgs,
    options: &BindingOptions,
) -> Result<Instruction, DecodeError> {
    validate_options("vault", "finalize_heartbeat", options)?;
    let mut writer = Writer::new();
    writer.raw(&[53, 156, 100, 192, 145, 238, 80, 255]);
    args.write(&mut writer)?;
    let mut metas = vec![
        AccountMeta {
            pubkey: accounts.caller,
            is_signer: true,
            is_writable: false,
        },
        AccountMeta {
            pubkey: accounts.vault_state,
            is_signer: false,
            is_writable: true,
        },
        AccountMeta {
            pubkey: accounts.usdc_pool,
            is_signer: false,
            is_writable: false,
        },
        AccountMeta {
            pubkey: accounts.usdt_pool,
            is_signer: false,
            is_writable: false,
        },
    ];
    metas.extend_from_slice(&options.remaining_accounts);
    Ok(Instruction {
        program_id: *config.vault_program_id(),
        accounts: metas,
        data: writer.finish(),
    })
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FlagTraderFailedInstructionArgs {
    pub trader_wallet: Pubkey,
    pub product_program_id: Pubkey,
    pub challenge_id: u64,
}
impl Wire for FlagTraderFailedInstructionArgs {
    fn read(reader: &mut Reader<'_>) -> Result<Self, DecodeError> {
        Ok(Self {
            trader_wallet: reader.pubkey()?,
            product_program_id: reader.pubkey()?,
            challenge_id: reader.u64()?,
        })
    }
    fn write(&self, writer: &mut Writer) -> Result<(), DecodeError> {
        writer.pubkey(self.trader_wallet);
        writer.pubkey(self.product_program_id);
        writer.u64(self.challenge_id);
        Ok(())
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FlagTraderFailedAccounts {
    pub sector_authority: Pubkey,
    pub product_registry: Pubkey,
    pub trader_state: Pubkey,
}
pub fn build_flag_trader_failed_instruction(
    config: &DevelopmentConfig,
    accounts: &FlagTraderFailedAccounts,
    args: &FlagTraderFailedInstructionArgs,
    options: &BindingOptions,
) -> Result<Instruction, DecodeError> {
    validate_options("vault", "flag_trader_failed", options)?;
    let mut writer = Writer::new();
    writer.raw(&[60, 230, 114, 103, 27, 235, 37, 129]);
    args.write(&mut writer)?;
    let mut metas = vec![
        AccountMeta {
            pubkey: accounts.sector_authority,
            is_signer: true,
            is_writable: false,
        },
        AccountMeta {
            pubkey: accounts.product_registry,
            is_signer: false,
            is_writable: false,
        },
        AccountMeta {
            pubkey: accounts.trader_state,
            is_signer: false,
            is_writable: true,
        },
    ];
    metas.extend_from_slice(&options.remaining_accounts);
    Ok(Instruction {
        program_id: *config.vault_program_id(),
        accounts: metas,
        data: writer.finish(),
    })
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InitVaultInstructionArgs {
    pub usdc_mint: Pubkey,
    pub usdt_mint: Pubkey,
}
impl Wire for InitVaultInstructionArgs {
    fn read(reader: &mut Reader<'_>) -> Result<Self, DecodeError> {
        Ok(Self {
            usdc_mint: reader.pubkey()?,
            usdt_mint: reader.pubkey()?,
        })
    }
    fn write(&self, writer: &mut Writer) -> Result<(), DecodeError> {
        writer.pubkey(self.usdc_mint);
        writer.pubkey(self.usdt_mint);
        Ok(())
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InitVaultAccounts {
    pub sl8_admin: Pubkey,
    pub rov_admin: Pubkey,
    pub vault_state: Pubkey,
    pub usdc_mint: Pubkey,
    pub usdt_mint: Pubkey,
    pub usdc_pool: Pubkey,
    pub usdt_pool: Pubkey,
    pub token_program: Pubkey,
    pub system_program: Pubkey,
}
pub fn build_init_vault_instruction(
    config: &DevelopmentConfig,
    accounts: &InitVaultAccounts,
    args: &InitVaultInstructionArgs,
    options: &BindingOptions,
) -> Result<Instruction, DecodeError> {
    validate_options("vault", "init_vault", options)?;
    if accounts.rov_admin != solana_pubkey::pubkey!("RovSQZxURnNgNkf7WkzRJTnhSBuN6tdfG2CQxp3rzKZ") {
        return Err(DecodeError::InvalidAddress);
    }
    if accounts.token_program
        != solana_pubkey::pubkey!("TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA")
    {
        return Err(DecodeError::InvalidAddress);
    }
    if accounts.system_program != solana_pubkey::pubkey!("11111111111111111111111111111111") {
        return Err(DecodeError::InvalidAddress);
    }
    let mut writer = Writer::new();
    writer.raw(&[77, 79, 85, 150, 33, 217, 52, 106]);
    args.write(&mut writer)?;
    let mut metas = vec![
        AccountMeta {
            pubkey: accounts.sl8_admin,
            is_signer: true,
            is_writable: true,
        },
        AccountMeta {
            pubkey: accounts.rov_admin,
            is_signer: true,
            is_writable: false,
        },
        AccountMeta {
            pubkey: accounts.vault_state,
            is_signer: false,
            is_writable: true,
        },
        AccountMeta {
            pubkey: accounts.usdc_mint,
            is_signer: false,
            is_writable: false,
        },
        AccountMeta {
            pubkey: accounts.usdt_mint,
            is_signer: false,
            is_writable: false,
        },
        AccountMeta {
            pubkey: accounts.usdc_pool,
            is_signer: false,
            is_writable: true,
        },
        AccountMeta {
            pubkey: accounts.usdt_pool,
            is_signer: false,
            is_writable: true,
        },
        AccountMeta {
            pubkey: accounts.token_program,
            is_signer: false,
            is_writable: false,
        },
        AccountMeta {
            pubkey: accounts.system_program,
            is_signer: false,
            is_writable: false,
        },
    ];
    metas.extend_from_slice(&options.remaining_accounts);
    Ok(Instruction {
        program_id: *config.vault_program_id(),
        accounts: metas,
        data: writer.finish(),
    })
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MarkAbandonedInstructionArgs {
    pub trader_wallet: Pubkey,
    pub product_program_id: Pubkey,
    pub challenge_id: u64,
}
impl Wire for MarkAbandonedInstructionArgs {
    fn read(reader: &mut Reader<'_>) -> Result<Self, DecodeError> {
        Ok(Self {
            trader_wallet: reader.pubkey()?,
            product_program_id: reader.pubkey()?,
            challenge_id: reader.u64()?,
        })
    }
    fn write(&self, writer: &mut Writer) -> Result<(), DecodeError> {
        writer.pubkey(self.trader_wallet);
        writer.pubkey(self.product_program_id);
        writer.u64(self.challenge_id);
        Ok(())
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MarkAbandonedAccounts {
    pub caller: Pubkey,
    pub product_registry: Pubkey,
    pub trader_state: Pubkey,
}
pub fn build_mark_abandoned_instruction(
    config: &DevelopmentConfig,
    accounts: &MarkAbandonedAccounts,
    args: &MarkAbandonedInstructionArgs,
    options: &BindingOptions,
) -> Result<Instruction, DecodeError> {
    validate_options("vault", "mark_abandoned", options)?;
    let mut writer = Writer::new();
    writer.raw(&[2, 20, 252, 203, 247, 72, 6, 175]);
    args.write(&mut writer)?;
    let mut metas = vec![
        AccountMeta {
            pubkey: accounts.caller,
            is_signer: true,
            is_writable: false,
        },
        AccountMeta {
            pubkey: accounts.product_registry,
            is_signer: false,
            is_writable: false,
        },
        AccountMeta {
            pubkey: accounts.trader_state,
            is_signer: false,
            is_writable: true,
        },
    ];
    metas.extend_from_slice(&options.remaining_accounts);
    Ok(Instruction {
        program_id: *config.vault_program_id(),
        accounts: metas,
        data: writer.finish(),
    })
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PauseProductInstructionArgs {
    pub product_program_id: Pubkey,
}
impl Wire for PauseProductInstructionArgs {
    fn read(reader: &mut Reader<'_>) -> Result<Self, DecodeError> {
        Ok(Self {
            product_program_id: reader.pubkey()?,
        })
    }
    fn write(&self, writer: &mut Writer) -> Result<(), DecodeError> {
        writer.pubkey(self.product_program_id);
        Ok(())
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PauseProductAccounts {
    pub sl8_admin: Pubkey,
    pub rov_admin: Pubkey,
    pub product_registry: Pubkey,
}
pub fn build_pause_product_instruction(
    config: &DevelopmentConfig,
    accounts: &PauseProductAccounts,
    args: &PauseProductInstructionArgs,
    options: &BindingOptions,
) -> Result<Instruction, DecodeError> {
    validate_options("vault", "pause_product", options)?;
    if accounts.rov_admin != solana_pubkey::pubkey!("RovSQZxURnNgNkf7WkzRJTnhSBuN6tdfG2CQxp3rzKZ") {
        return Err(DecodeError::InvalidAddress);
    }
    let mut writer = Writer::new();
    writer.raw(&[146, 44, 126, 129, 251, 223, 185, 185]);
    args.write(&mut writer)?;
    let mut metas = vec![
        AccountMeta {
            pubkey: accounts.sl8_admin,
            is_signer: true,
            is_writable: false,
        },
        AccountMeta {
            pubkey: accounts.rov_admin,
            is_signer: true,
            is_writable: false,
        },
        AccountMeta {
            pubkey: accounts.product_registry,
            is_signer: false,
            is_writable: true,
        },
    ];
    metas.extend_from_slice(&options.remaining_accounts);
    Ok(Instruction {
        program_id: *config.vault_program_id(),
        accounts: metas,
        data: writer.finish(),
    })
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReactivateProductInstructionArgs {
    pub product_program_id: Pubkey,
}
impl Wire for ReactivateProductInstructionArgs {
    fn read(reader: &mut Reader<'_>) -> Result<Self, DecodeError> {
        Ok(Self {
            product_program_id: reader.pubkey()?,
        })
    }
    fn write(&self, writer: &mut Writer) -> Result<(), DecodeError> {
        writer.pubkey(self.product_program_id);
        Ok(())
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReactivateProductAccounts {
    pub sl8_admin: Pubkey,
    pub rov_admin: Pubkey,
    pub product_registry: Pubkey,
}
pub fn build_reactivate_product_instruction(
    config: &DevelopmentConfig,
    accounts: &ReactivateProductAccounts,
    args: &ReactivateProductInstructionArgs,
    options: &BindingOptions,
) -> Result<Instruction, DecodeError> {
    validate_options("vault", "reactivate_product", options)?;
    if accounts.rov_admin != solana_pubkey::pubkey!("RovSQZxURnNgNkf7WkzRJTnhSBuN6tdfG2CQxp3rzKZ") {
        return Err(DecodeError::InvalidAddress);
    }
    let mut writer = Writer::new();
    writer.raw(&[111, 53, 231, 254, 125, 104, 3, 193]);
    args.write(&mut writer)?;
    let mut metas = vec![
        AccountMeta {
            pubkey: accounts.sl8_admin,
            is_signer: true,
            is_writable: false,
        },
        AccountMeta {
            pubkey: accounts.rov_admin,
            is_signer: true,
            is_writable: false,
        },
        AccountMeta {
            pubkey: accounts.product_registry,
            is_signer: false,
            is_writable: true,
        },
    ];
    metas.extend_from_slice(&options.remaining_accounts);
    Ok(Instruction {
        program_id: *config.vault_program_id(),
        accounts: metas,
        data: writer.finish(),
    })
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReconcileProductInstructionArgs {
    pub product_program_id: Pubkey,
}
impl Wire for ReconcileProductInstructionArgs {
    fn read(reader: &mut Reader<'_>) -> Result<Self, DecodeError> {
        Ok(Self {
            product_program_id: reader.pubkey()?,
        })
    }
    fn write(&self, writer: &mut Writer) -> Result<(), DecodeError> {
        writer.pubkey(self.product_program_id);
        Ok(())
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReconcileProductAccounts {
    pub caller: Pubkey,
    pub product_registry: Pubkey,
    pub payout_tally: Pubkey,
}
pub fn build_reconcile_product_instruction(
    config: &DevelopmentConfig,
    accounts: &ReconcileProductAccounts,
    args: &ReconcileProductInstructionArgs,
    options: &BindingOptions,
) -> Result<Instruction, DecodeError> {
    validate_options("vault", "reconcile_product", options)?;
    let mut writer = Writer::new();
    writer.raw(&[196, 97, 47, 23, 32, 65, 106, 50]);
    args.write(&mut writer)?;
    let mut metas = vec![
        AccountMeta {
            pubkey: accounts.caller,
            is_signer: true,
            is_writable: false,
        },
        AccountMeta {
            pubkey: accounts.product_registry,
            is_signer: false,
            is_writable: true,
        },
        AccountMeta {
            pubkey: accounts.payout_tally,
            is_signer: false,
            is_writable: false,
        },
    ];
    metas.extend_from_slice(&options.remaining_accounts);
    Ok(Instruction {
        program_id: *config.vault_program_id(),
        accounts: metas,
        data: writer.finish(),
    })
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecordActivityInstructionArgs {
    pub trader_wallet: Pubkey,
    pub product_program_id: Pubkey,
    pub challenge_id: u64,
}
impl Wire for RecordActivityInstructionArgs {
    fn read(reader: &mut Reader<'_>) -> Result<Self, DecodeError> {
        Ok(Self {
            trader_wallet: reader.pubkey()?,
            product_program_id: reader.pubkey()?,
            challenge_id: reader.u64()?,
        })
    }
    fn write(&self, writer: &mut Writer) -> Result<(), DecodeError> {
        writer.pubkey(self.trader_wallet);
        writer.pubkey(self.product_program_id);
        writer.u64(self.challenge_id);
        Ok(())
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecordActivityAccounts {
    pub sector_authority: Pubkey,
    pub product_registry: Pubkey,
    pub trader_state: Pubkey,
}
pub fn build_record_activity_instruction(
    config: &DevelopmentConfig,
    accounts: &RecordActivityAccounts,
    args: &RecordActivityInstructionArgs,
    options: &BindingOptions,
) -> Result<Instruction, DecodeError> {
    validate_options("vault", "record_activity", options)?;
    let mut writer = Writer::new();
    writer.raw(&[199, 86, 104, 65, 200, 211, 71, 50]);
    args.write(&mut writer)?;
    let mut metas = vec![
        AccountMeta {
            pubkey: accounts.sector_authority,
            is_signer: true,
            is_writable: false,
        },
        AccountMeta {
            pubkey: accounts.product_registry,
            is_signer: false,
            is_writable: false,
        },
        AccountMeta {
            pubkey: accounts.trader_state,
            is_signer: false,
            is_writable: true,
        },
    ];
    metas.extend_from_slice(&options.remaining_accounts);
    Ok(Instruction {
        program_id: *config.vault_program_id(),
        accounts: metas,
        data: writer.finish(),
    })
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RegisterProductInstructionArgs {
    pub product_program_id: Pubkey,
    pub fee_split_bps: u16,
    pub challenge_sizes: Vec<ChallengeSize>,
    pub max_payout_count: u64,
    pub reset_price_bps: Vec<u16>,
}
impl Wire for RegisterProductInstructionArgs {
    fn read(reader: &mut Reader<'_>) -> Result<Self, DecodeError> {
        Ok(Self {
            product_program_id: reader.pubkey()?,
            fee_split_bps: reader.u16()?,
            challenge_sizes: reader.vector(ChallengeSize::read)?,
            max_payout_count: reader.u64()?,
            reset_price_bps: reader.vector(Reader::u16)?,
        })
    }
    fn write(&self, writer: &mut Writer) -> Result<(), DecodeError> {
        writer.pubkey(self.product_program_id);
        writer.u16(self.fee_split_bps);
        writer.count(self.challenge_sizes.len())?;
        for item in &self.challenge_sizes {
            (*item).write(writer)?;
        }
        writer.u64(self.max_payout_count);
        writer.count(self.reset_price_bps.len())?;
        for item in &self.reset_price_bps {
            writer.u16(*item);
        }
        Ok(())
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RegisterProductAccounts {
    pub sl8_admin: Pubkey,
    pub rov_admin: Pubkey,
    pub product_registry: Pubkey,
    pub system_program: Pubkey,
}
pub fn build_register_product_instruction(
    config: &DevelopmentConfig,
    accounts: &RegisterProductAccounts,
    args: &RegisterProductInstructionArgs,
    options: &BindingOptions,
) -> Result<Instruction, DecodeError> {
    validate_options("vault", "register_product", options)?;
    if accounts.rov_admin != solana_pubkey::pubkey!("RovSQZxURnNgNkf7WkzRJTnhSBuN6tdfG2CQxp3rzKZ") {
        return Err(DecodeError::InvalidAddress);
    }
    if accounts.system_program != solana_pubkey::pubkey!("11111111111111111111111111111111") {
        return Err(DecodeError::InvalidAddress);
    }
    let mut writer = Writer::new();
    writer.raw(&[224, 97, 195, 220, 124, 218, 78, 43]);
    args.write(&mut writer)?;
    let mut metas = vec![
        AccountMeta {
            pubkey: accounts.sl8_admin,
            is_signer: true,
            is_writable: true,
        },
        AccountMeta {
            pubkey: accounts.rov_admin,
            is_signer: true,
            is_writable: false,
        },
        AccountMeta {
            pubkey: accounts.product_registry,
            is_signer: false,
            is_writable: true,
        },
        AccountMeta {
            pubkey: accounts.system_program,
            is_signer: false,
            is_writable: false,
        },
    ];
    metas.extend_from_slice(&options.remaining_accounts);
    Ok(Instruction {
        program_id: *config.vault_program_id(),
        accounts: metas,
        data: writer.finish(),
    })
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RequestBondPayoutInstructionArgs {
    pub deposit_index: u64,
}
impl Wire for RequestBondPayoutInstructionArgs {
    fn read(reader: &mut Reader<'_>) -> Result<Self, DecodeError> {
        Ok(Self {
            deposit_index: reader.u64()?,
        })
    }
    fn write(&self, writer: &mut Writer) -> Result<(), DecodeError> {
        writer.u64(self.deposit_index);
        Ok(())
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RequestBondPayoutAccounts {
    pub depositor: Pubkey,
    pub vault_state: Pubkey,
    pub bond_position: Pubkey,
    pub bond_cap_tracker: Pubkey,
    pub payout_claim: Pubkey,
    pub system_program: Pubkey,
}
pub fn build_request_bond_payout_instruction(
    config: &DevelopmentConfig,
    accounts: &RequestBondPayoutAccounts,
    args: &RequestBondPayoutInstructionArgs,
    options: &BindingOptions,
) -> Result<Instruction, DecodeError> {
    validate_options("vault", "request_bond_payout", options)?;
    if accounts.system_program != solana_pubkey::pubkey!("11111111111111111111111111111111") {
        return Err(DecodeError::InvalidAddress);
    }
    let mut writer = Writer::new();
    writer.raw(&[5, 44, 214, 232, 231, 74, 97, 219]);
    args.write(&mut writer)?;
    let mut metas = vec![
        AccountMeta {
            pubkey: accounts.depositor,
            is_signer: true,
            is_writable: true,
        },
        AccountMeta {
            pubkey: accounts.vault_state,
            is_signer: false,
            is_writable: true,
        },
        AccountMeta {
            pubkey: accounts.bond_position,
            is_signer: false,
            is_writable: true,
        },
        AccountMeta {
            pubkey: accounts.bond_cap_tracker,
            is_signer: false,
            is_writable: true,
        },
        AccountMeta {
            pubkey: accounts.payout_claim,
            is_signer: false,
            is_writable: true,
        },
        AccountMeta {
            pubkey: accounts.system_program,
            is_signer: false,
            is_writable: false,
        },
    ];
    metas.extend_from_slice(&options.remaining_accounts);
    Ok(Instruction {
        program_id: *config.vault_program_id(),
        accounts: metas,
        data: writer.finish(),
    })
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RequestPayoutInstructionArgs {
    pub trader_wallet: Pubkey,
    pub amount: u64,
    pub product_program_id: Pubkey,
    pub challenge_id: u64,
    pub proposed_request_id: u64,
}
impl Wire for RequestPayoutInstructionArgs {
    fn read(reader: &mut Reader<'_>) -> Result<Self, DecodeError> {
        Ok(Self {
            trader_wallet: reader.pubkey()?,
            amount: reader.u64()?,
            product_program_id: reader.pubkey()?,
            challenge_id: reader.u64()?,
            proposed_request_id: reader.u64()?,
        })
    }
    fn write(&self, writer: &mut Writer) -> Result<(), DecodeError> {
        writer.pubkey(self.trader_wallet);
        writer.u64(self.amount);
        writer.pubkey(self.product_program_id);
        writer.u64(self.challenge_id);
        writer.u64(self.proposed_request_id);
        Ok(())
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RequestPayoutAccounts {
    pub sector_authority: Pubkey,
    pub product_registry: Pubkey,
    pub trader_state: Pubkey,
    pub vault_state: Pubkey,
    pub payout_claim: Pubkey,
    pub payer: Pubkey,
    pub system_program: Pubkey,
}
pub fn build_request_payout_instruction(
    config: &DevelopmentConfig,
    accounts: &RequestPayoutAccounts,
    args: &RequestPayoutInstructionArgs,
    options: &BindingOptions,
) -> Result<Instruction, DecodeError> {
    validate_options("vault", "request_payout", options)?;
    if accounts.system_program != solana_pubkey::pubkey!("11111111111111111111111111111111") {
        return Err(DecodeError::InvalidAddress);
    }
    let mut writer = Writer::new();
    writer.raw(&[5, 176, 110, 197, 172, 177, 64, 200]);
    args.write(&mut writer)?;
    let mut metas = vec![
        AccountMeta {
            pubkey: accounts.sector_authority,
            is_signer: true,
            is_writable: false,
        },
        AccountMeta {
            pubkey: accounts.product_registry,
            is_signer: false,
            is_writable: true,
        },
        AccountMeta {
            pubkey: accounts.trader_state,
            is_signer: false,
            is_writable: true,
        },
        AccountMeta {
            pubkey: accounts.vault_state,
            is_signer: false,
            is_writable: true,
        },
        AccountMeta {
            pubkey: accounts.payout_claim,
            is_signer: false,
            is_writable: true,
        },
        AccountMeta {
            pubkey: accounts.payer,
            is_signer: true,
            is_writable: true,
        },
        AccountMeta {
            pubkey: accounts.system_program,
            is_signer: false,
            is_writable: false,
        },
    ];
    metas.extend_from_slice(&options.remaining_accounts);
    Ok(Instruction {
        program_id: *config.vault_program_id(),
        accounts: metas,
        data: writer.finish(),
    })
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SettleClaimsInstructionArgs {}
impl Wire for SettleClaimsInstructionArgs {
    fn read(_reader: &mut Reader<'_>) -> Result<Self, DecodeError> {
        Ok(Self {})
    }
    fn write(&self, _writer: &mut Writer) -> Result<(), DecodeError> {
        Ok(())
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SettleClaimsAccounts {
    pub caller: Pubkey,
    pub vault_state: Pubkey,
    pub usdc_mint: Pubkey,
    pub usdt_mint: Pubkey,
    pub usdc_pool: Pubkey,
    pub usdt_pool: Pubkey,
    pub token_program: Pubkey,
}
pub fn build_settle_claims_instruction(
    config: &DevelopmentConfig,
    accounts: &SettleClaimsAccounts,
    args: &SettleClaimsInstructionArgs,
    options: &BindingOptions,
) -> Result<Instruction, DecodeError> {
    validate_options("vault", "settle_claims", options)?;
    if accounts.token_program
        != solana_pubkey::pubkey!("TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA")
    {
        return Err(DecodeError::InvalidAddress);
    }
    let mut writer = Writer::new();
    writer.raw(&[58, 91, 9, 15, 201, 59, 179, 94]);
    args.write(&mut writer)?;
    let mut metas = vec![
        AccountMeta {
            pubkey: accounts.caller,
            is_signer: true,
            is_writable: true,
        },
        AccountMeta {
            pubkey: accounts.vault_state,
            is_signer: false,
            is_writable: true,
        },
        AccountMeta {
            pubkey: accounts.usdc_mint,
            is_signer: false,
            is_writable: false,
        },
        AccountMeta {
            pubkey: accounts.usdt_mint,
            is_signer: false,
            is_writable: false,
        },
        AccountMeta {
            pubkey: accounts.usdc_pool,
            is_signer: false,
            is_writable: true,
        },
        AccountMeta {
            pubkey: accounts.usdt_pool,
            is_signer: false,
            is_writable: true,
        },
        AccountMeta {
            pubkey: accounts.token_program,
            is_signer: false,
            is_writable: false,
        },
    ];
    metas.extend_from_slice(&options.remaining_accounts);
    Ok(Instruction {
        program_id: *config.vault_program_id(),
        accounts: metas,
        data: writer.finish(),
    })
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UpdateProductConfigInstructionArgs {
    pub product_program_id: Pubkey,
    pub challenge_sizes: Vec<ChallengeSize>,
    pub fee_split_bps: u16,
    pub max_payout_count: u64,
    pub reset_price_bps: Vec<u16>,
}
impl Wire for UpdateProductConfigInstructionArgs {
    fn read(reader: &mut Reader<'_>) -> Result<Self, DecodeError> {
        Ok(Self {
            product_program_id: reader.pubkey()?,
            challenge_sizes: reader.vector(ChallengeSize::read)?,
            fee_split_bps: reader.u16()?,
            max_payout_count: reader.u64()?,
            reset_price_bps: reader.vector(Reader::u16)?,
        })
    }
    fn write(&self, writer: &mut Writer) -> Result<(), DecodeError> {
        writer.pubkey(self.product_program_id);
        writer.count(self.challenge_sizes.len())?;
        for item in &self.challenge_sizes {
            (*item).write(writer)?;
        }
        writer.u16(self.fee_split_bps);
        writer.u64(self.max_payout_count);
        writer.count(self.reset_price_bps.len())?;
        for item in &self.reset_price_bps {
            writer.u16(*item);
        }
        Ok(())
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UpdateProductConfigAccounts {
    pub sl8_admin: Pubkey,
    pub rov_admin: Pubkey,
    pub product_registry: Pubkey,
}
pub fn build_update_product_config_instruction(
    config: &DevelopmentConfig,
    accounts: &UpdateProductConfigAccounts,
    args: &UpdateProductConfigInstructionArgs,
    options: &BindingOptions,
) -> Result<Instruction, DecodeError> {
    validate_options("vault", "update_product_config", options)?;
    if accounts.rov_admin != solana_pubkey::pubkey!("RovSQZxURnNgNkf7WkzRJTnhSBuN6tdfG2CQxp3rzKZ") {
        return Err(DecodeError::InvalidAddress);
    }
    let mut writer = Writer::new();
    writer.raw(&[148, 82, 249, 211, 243, 20, 93, 174]);
    args.write(&mut writer)?;
    let mut metas = vec![
        AccountMeta {
            pubkey: accounts.sl8_admin,
            is_signer: true,
            is_writable: false,
        },
        AccountMeta {
            pubkey: accounts.rov_admin,
            is_signer: true,
            is_writable: false,
        },
        AccountMeta {
            pubkey: accounts.product_registry,
            is_signer: false,
            is_writable: true,
        },
    ];
    metas.extend_from_slice(&options.remaining_accounts);
    Ok(Instruction {
        program_id: *config.vault_program_id(),
        accounts: metas,
        data: writer.finish(),
    })
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DecodedInstruction {
    AdminWithdrawMarketingFunds(Box<AdminWithdrawMarketingFundsInstructionArgs>),
    BeginHeartbeat(Box<BeginHeartbeatInstructionArgs>),
    DepositBond(Box<DepositBondInstructionArgs>),
    DepositFee(Box<DepositFeeInstructionArgs>),
    DepositReset(Box<DepositResetInstructionArgs>),
    FinalizeHeartbeat(Box<FinalizeHeartbeatInstructionArgs>),
    FlagTraderFailed(Box<FlagTraderFailedInstructionArgs>),
    InitVault(Box<InitVaultInstructionArgs>),
    MarkAbandoned(Box<MarkAbandonedInstructionArgs>),
    PauseProduct(Box<PauseProductInstructionArgs>),
    ReactivateProduct(Box<ReactivateProductInstructionArgs>),
    ReconcileProduct(Box<ReconcileProductInstructionArgs>),
    RecordActivity(Box<RecordActivityInstructionArgs>),
    RegisterProduct(Box<RegisterProductInstructionArgs>),
    RequestBondPayout(Box<RequestBondPayoutInstructionArgs>),
    RequestPayout(Box<RequestPayoutInstructionArgs>),
    SettleClaims(Box<SettleClaimsInstructionArgs>),
    UpdateProductConfig(Box<UpdateProductConfigInstructionArgs>),
}
pub fn decode_instruction(
    config: &DevelopmentConfig,
    program: &Pubkey,
    data: &[u8],
) -> Result<DecodedInstruction, DecodeError> {
    if program != config.vault_program_id() {
        return Err(DecodeError::WrongOwner);
    }
    let mut reader = Reader::new(data);
    let decoded = match reader.array::<8>()? {
        [149, 0, 251, 20, 103, 248, 17, 186] => {
            DecodedInstruction::AdminWithdrawMarketingFunds(Box::new(
                AdminWithdrawMarketingFundsInstructionArgs::read(&mut reader)?,
            ))
        }
        [38, 124, 157, 86, 152, 121, 160, 149] => DecodedInstruction::BeginHeartbeat(Box::new(
            BeginHeartbeatInstructionArgs::read(&mut reader)?,
        )),
        [120, 89, 18, 253, 112, 125, 87, 255] => DecodedInstruction::DepositBond(Box::new(
            DepositBondInstructionArgs::read(&mut reader)?,
        )),
        [11, 51, 105, 140, 198, 229, 7, 77] => {
            DecodedInstruction::DepositFee(Box::new(DepositFeeInstructionArgs::read(&mut reader)?))
        }
        [25, 27, 129, 85, 180, 120, 189, 155] => DecodedInstruction::DepositReset(Box::new(
            DepositResetInstructionArgs::read(&mut reader)?,
        )),
        [53, 156, 100, 192, 145, 238, 80, 255] => DecodedInstruction::FinalizeHeartbeat(Box::new(
            FinalizeHeartbeatInstructionArgs::read(&mut reader)?,
        )),
        [60, 230, 114, 103, 27, 235, 37, 129] => DecodedInstruction::FlagTraderFailed(Box::new(
            FlagTraderFailedInstructionArgs::read(&mut reader)?,
        )),
        [77, 79, 85, 150, 33, 217, 52, 106] => {
            DecodedInstruction::InitVault(Box::new(InitVaultInstructionArgs::read(&mut reader)?))
        }
        [2, 20, 252, 203, 247, 72, 6, 175] => DecodedInstruction::MarkAbandoned(Box::new(
            MarkAbandonedInstructionArgs::read(&mut reader)?,
        )),
        [146, 44, 126, 129, 251, 223, 185, 185] => DecodedInstruction::PauseProduct(Box::new(
            PauseProductInstructionArgs::read(&mut reader)?,
        )),
        [111, 53, 231, 254, 125, 104, 3, 193] => DecodedInstruction::ReactivateProduct(Box::new(
            ReactivateProductInstructionArgs::read(&mut reader)?,
        )),
        [196, 97, 47, 23, 32, 65, 106, 50] => DecodedInstruction::ReconcileProduct(Box::new(
            ReconcileProductInstructionArgs::read(&mut reader)?,
        )),
        [199, 86, 104, 65, 200, 211, 71, 50] => DecodedInstruction::RecordActivity(Box::new(
            RecordActivityInstructionArgs::read(&mut reader)?,
        )),
        [224, 97, 195, 220, 124, 218, 78, 43] => DecodedInstruction::RegisterProduct(Box::new(
            RegisterProductInstructionArgs::read(&mut reader)?,
        )),
        [5, 44, 214, 232, 231, 74, 97, 219] => DecodedInstruction::RequestBondPayout(Box::new(
            RequestBondPayoutInstructionArgs::read(&mut reader)?,
        )),
        [5, 176, 110, 197, 172, 177, 64, 200] => DecodedInstruction::RequestPayout(Box::new(
            RequestPayoutInstructionArgs::read(&mut reader)?,
        )),
        [58, 91, 9, 15, 201, 59, 179, 94] => DecodedInstruction::SettleClaims(Box::new(
            SettleClaimsInstructionArgs::read(&mut reader)?,
        )),
        [148, 82, 249, 211, 243, 20, 93, 174] => DecodedInstruction::UpdateProductConfig(Box::new(
            UpdateProductConfigInstructionArgs::read(&mut reader)?,
        )),
        _ => return Err(DecodeError::InvalidDiscriminator),
    };
    reader.finish()?;
    Ok(decoded)
}
