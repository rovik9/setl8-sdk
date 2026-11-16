use crate::bindings::{validate_options, AdminApproval, BindingOptions, Wire, Writer};
use crate::wire::Reader;
use crate::{AccountMeta, DecodeError, DevelopmentConfig, Instruction, Pubkey};
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CreateMarketArgs {
    pub market_id: u16,
    pub class: u8,
    pub params: MarketParams,
}
impl Wire for CreateMarketArgs {
    fn read(reader: &mut Reader<'_>) -> Result<Self, DecodeError> {
        Ok(Self {
            market_id: reader.u16()?,
            class: reader.u8()?,
            params: MarketParams::read(reader)?,
        })
    }
    fn write(&self, writer: &mut Writer) -> Result<(), DecodeError> {
        writer.u16(self.market_id);
        writer.u8(self.class);
        (self.params).write(writer)?;
        Ok(())
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InitConfigArgs {
    pub evaluator: Pubkey,
    pub vault_program: Pubkey,
    pub sl8_wallet: Pubkey,
    pub pass_delay_secs: u32,
    pub max_payout_per_window: u64,
    pub window_secs: u32,
}
impl Wire for InitConfigArgs {
    fn read(reader: &mut Reader<'_>) -> Result<Self, DecodeError> {
        Ok(Self {
            evaluator: reader.pubkey()?,
            vault_program: reader.pubkey()?,
            sl8_wallet: reader.pubkey()?,
            pass_delay_secs: reader.u32()?,
            max_payout_per_window: reader.u64()?,
            window_secs: reader.u32()?,
        })
    }
    fn write(&self, writer: &mut Writer) -> Result<(), DecodeError> {
        writer.pubkey(self.evaluator);
        writer.pubkey(self.vault_program);
        writer.pubkey(self.sl8_wallet);
        writer.u32(self.pass_delay_secs);
        writer.u64(self.max_payout_per_window);
        writer.u32(self.window_secs);
        Ok(())
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MarketParams {
    pub status: u8,
    pub feed_id: [u8; 32],
    pub max_age_secs: u16,
    pub qty_step: u64,
    pub qty_min: u64,
    pub max_notional_usd: u64,
    pub session_count: u8,
    pub sessions: [Session; 6],
    pub quote_conv_market: u16,
}
impl Wire for MarketParams {
    fn read(reader: &mut Reader<'_>) -> Result<Self, DecodeError> {
        Ok(Self {
            status: reader.u8()?,
            feed_id: reader.array::<32>()?,
            max_age_secs: reader.u16()?,
            qty_step: reader.u64()?,
            qty_min: reader.u64()?,
            max_notional_usd: reader.u64()?,
            session_count: reader.u8()?,
            sessions: [
                Session::read(reader)?,
                Session::read(reader)?,
                Session::read(reader)?,
                Session::read(reader)?,
                Session::read(reader)?,
                Session::read(reader)?,
            ],
            quote_conv_market: reader.u16()?,
        })
    }
    fn write(&self, writer: &mut Writer) -> Result<(), DecodeError> {
        writer.u8(self.status);
        writer.raw(&self.feed_id);
        writer.u16(self.max_age_secs);
        writer.u64(self.qty_step);
        writer.u64(self.qty_min);
        writer.u64(self.max_notional_usd);
        writer.u8(self.session_count);
        for item in &self.sessions {
            (*item).write(writer)?;
        }
        writer.u16(self.quote_conv_market);
        Ok(())
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RuleSetArgs {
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
}
impl Wire for RuleSetArgs {
    fn read(reader: &mut Reader<'_>) -> Result<Self, DecodeError> {
        Ok(Self {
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
        })
    }
    fn write(&self, writer: &mut Writer) -> Result<(), DecodeError> {
        writer.u16(self.version);
        writer.u16(self.fee_bps);
        writer.u8(self.tier_count);
        writer.u8(self.ladder_len);
        for item in &self.leverage_x {
            writer.u16(*item);
        }
        for item in &self.holding_fee_e6 {
            writer.u32(*item);
        }
        for item in &self.commission_e6 {
            writer.u32(*item);
        }
        for item in &self.tier_size {
            writer.u64(*item);
        }
        for item in &self.tier_cost {
            writer.u64(*item);
        }
        for item in &self.reset_ladder_bps {
            writer.u16(*item);
        }
        for item in &self.spread_e6 {
            writer.u16(*item);
        }
        Ok(())
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Session {
    pub start_min: u16,
    pub end_min: u16,
}
impl Wire for Session {
    fn read(reader: &mut Reader<'_>) -> Result<Self, DecodeError> {
        Ok(Self {
            start_min: reader.u16()?,
            end_min: reader.u16()?,
        })
    }
    fn write(&self, writer: &mut Writer) -> Result<(), DecodeError> {
        writer.u16(self.start_min);
        writer.u16(self.end_min);
        Ok(())
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UpdateMarketArgs {
    pub market_id: u16,
    pub params: MarketParams,
}
impl Wire for UpdateMarketArgs {
    fn read(reader: &mut Reader<'_>) -> Result<Self, DecodeError> {
        Ok(Self {
            market_id: reader.u16()?,
            params: MarketParams::read(reader)?,
        })
    }
    fn write(&self, writer: &mut Writer) -> Result<(), DecodeError> {
        writer.u16(self.market_id);
        (self.params).write(writer)?;
        Ok(())
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BanWalletInstructionArgs {
    pub trader: Pubkey,
    pub evidence_hash: [u8; 32],
}
impl Wire for BanWalletInstructionArgs {
    fn read(reader: &mut Reader<'_>) -> Result<Self, DecodeError> {
        Ok(Self {
            trader: reader.pubkey()?,
            evidence_hash: reader.array::<32>()?,
        })
    }
    fn write(&self, writer: &mut Writer) -> Result<(), DecodeError> {
        writer.pubkey(self.trader);
        writer.raw(&self.evidence_hash);
        Ok(())
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BanWalletAccounts {
    pub payer: Pubkey,
    pub config: Pubkey,
    pub admin_a: Pubkey,
    pub admin_b: Pubkey,
    pub wallet: Pubkey,
    pub system_program: Pubkey,
    pub event_authority: Pubkey,
    pub program: Pubkey,
}
pub fn build_ban_wallet_instruction(
    config: &DevelopmentConfig,
    accounts: &BanWalletAccounts,
    args: &BanWalletInstructionArgs,
    options: &BindingOptions,
) -> Result<Instruction, DecodeError> {
    validate_options("lev", "ban_wallet", options)?;
    if accounts.system_program != solana_pubkey::pubkey!("11111111111111111111111111111111") {
        return Err(DecodeError::InvalidAddress);
    }
    if options.admin_approval != AdminApproval::Both {
        return Err(DecodeError::InvalidValue);
    }
    let mut writer = Writer::new();
    writer.raw(&[149, 17, 211, 245, 234, 34, 216, 70]);
    args.write(&mut writer)?;
    let mut metas = vec![
        AccountMeta {
            pubkey: accounts.payer,
            is_signer: true,
            is_writable: true,
        },
        AccountMeta {
            pubkey: accounts.config,
            is_signer: false,
            is_writable: false,
        },
        AccountMeta {
            pubkey: accounts.admin_a,
            is_signer: options.admin_approval != AdminApproval::AdminB,
            is_writable: false,
        },
        AccountMeta {
            pubkey: accounts.admin_b,
            is_signer: options.admin_approval != AdminApproval::AdminA,
            is_writable: false,
        },
        AccountMeta {
            pubkey: accounts.wallet,
            is_signer: false,
            is_writable: true,
        },
        AccountMeta {
            pubkey: accounts.system_program,
            is_signer: false,
            is_writable: false,
        },
        AccountMeta {
            pubkey: accounts.event_authority,
            is_signer: false,
            is_writable: false,
        },
        AccountMeta {
            pubkey: accounts.program,
            is_signer: false,
            is_writable: false,
        },
    ];
    metas.extend_from_slice(&options.remaining_accounts);
    Ok(Instruction {
        program_id: *config.lev_program_id(),
        accounts: metas,
        data: writer.finish(),
    })
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CancelPassInstructionArgs {}
impl Wire for CancelPassInstructionArgs {
    fn read(_reader: &mut Reader<'_>) -> Result<Self, DecodeError> {
        Ok(Self {})
    }
    fn write(&self, _writer: &mut Writer) -> Result<(), DecodeError> {
        Ok(())
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CancelPassAccounts {
    pub trader: Pubkey,
    pub trading_account: Pubkey,
    pub event_authority: Pubkey,
    pub program: Pubkey,
}
pub fn build_cancel_pass_instruction(
    config: &DevelopmentConfig,
    accounts: &CancelPassAccounts,
    args: &CancelPassInstructionArgs,
    options: &BindingOptions,
) -> Result<Instruction, DecodeError> {
    validate_options("lev", "cancel_pass", options)?;
    let mut writer = Writer::new();
    writer.raw(&[136, 162, 112, 3, 11, 224, 120, 151]);
    args.write(&mut writer)?;
    let mut metas = vec![
        AccountMeta {
            pubkey: accounts.trader,
            is_signer: true,
            is_writable: false,
        },
        AccountMeta {
            pubkey: accounts.trading_account,
            is_signer: false,
            is_writable: true,
        },
        AccountMeta {
            pubkey: accounts.event_authority,
            is_signer: false,
            is_writable: false,
        },
        AccountMeta {
            pubkey: accounts.program,
            is_signer: false,
            is_writable: false,
        },
    ];
    metas.extend_from_slice(&options.remaining_accounts);
    Ok(Instruction {
        program_id: *config.lev_program_id(),
        accounts: metas,
        data: writer.finish(),
    })
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CloseAccountInstructionArgs {}
impl Wire for CloseAccountInstructionArgs {
    fn read(_reader: &mut Reader<'_>) -> Result<Self, DecodeError> {
        Ok(Self {})
    }
    fn write(&self, _writer: &mut Writer) -> Result<(), DecodeError> {
        Ok(())
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CloseAccountAccounts {
    pub trader: Pubkey,
    pub trading_account: Pubkey,
}
pub fn build_close_account_instruction(
    config: &DevelopmentConfig,
    accounts: &CloseAccountAccounts,
    args: &CloseAccountInstructionArgs,
    options: &BindingOptions,
) -> Result<Instruction, DecodeError> {
    validate_options("lev", "close_account", options)?;
    let mut writer = Writer::new();
    writer.raw(&[125, 255, 149, 14, 110, 34, 72, 24]);
    args.write(&mut writer)?;
    let mut metas = vec![
        AccountMeta {
            pubkey: accounts.trader,
            is_signer: true,
            is_writable: true,
        },
        AccountMeta {
            pubkey: accounts.trading_account,
            is_signer: false,
            is_writable: true,
        },
    ];
    metas.extend_from_slice(&options.remaining_accounts);
    Ok(Instruction {
        program_id: *config.lev_program_id(),
        accounts: metas,
        data: writer.finish(),
    })
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConfirmPassInstructionArgs {}
impl Wire for ConfirmPassInstructionArgs {
    fn read(_reader: &mut Reader<'_>) -> Result<Self, DecodeError> {
        Ok(Self {})
    }
    fn write(&self, _writer: &mut Writer) -> Result<(), DecodeError> {
        Ok(())
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConfirmPassAccounts {
    pub evaluator: Pubkey,
    pub trading_account: Pubkey,
    pub config: Pubkey,
    pub event_authority: Pubkey,
    pub program: Pubkey,
}
pub fn build_confirm_pass_instruction(
    config: &DevelopmentConfig,
    accounts: &ConfirmPassAccounts,
    args: &ConfirmPassInstructionArgs,
    options: &BindingOptions,
) -> Result<Instruction, DecodeError> {
    validate_options("lev", "confirm_pass", options)?;
    let mut writer = Writer::new();
    writer.raw(&[164, 43, 219, 233, 11, 117, 244, 186]);
    args.write(&mut writer)?;
    let mut metas = vec![
        AccountMeta {
            pubkey: accounts.evaluator,
            is_signer: true,
            is_writable: false,
        },
        AccountMeta {
            pubkey: accounts.trading_account,
            is_signer: false,
            is_writable: true,
        },
        AccountMeta {
            pubkey: accounts.config,
            is_signer: false,
            is_writable: false,
        },
        AccountMeta {
            pubkey: accounts.event_authority,
            is_signer: false,
            is_writable: false,
        },
        AccountMeta {
            pubkey: accounts.program,
            is_signer: false,
            is_writable: false,
        },
    ];
    metas.extend_from_slice(&options.remaining_accounts);
    Ok(Instruction {
        program_id: *config.lev_program_id(),
        accounts: metas,
        data: writer.finish(),
    })
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CreateMarketInstructionArgs {
    pub args: CreateMarketArgs,
}
impl Wire for CreateMarketInstructionArgs {
    fn read(reader: &mut Reader<'_>) -> Result<Self, DecodeError> {
        Ok(Self {
            args: CreateMarketArgs::read(reader)?,
        })
    }
    fn write(&self, writer: &mut Writer) -> Result<(), DecodeError> {
        (self.args).write(writer)?;
        Ok(())
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CreateMarketAccounts {
    pub payer: Pubkey,
    pub config: Pubkey,
    pub admin_a: Pubkey,
    pub admin_b: Pubkey,
    pub market: Pubkey,
    pub system_program: Pubkey,
    pub event_authority: Pubkey,
    pub program: Pubkey,
}
pub fn build_create_market_instruction(
    config: &DevelopmentConfig,
    accounts: &CreateMarketAccounts,
    args: &CreateMarketInstructionArgs,
    options: &BindingOptions,
) -> Result<Instruction, DecodeError> {
    validate_options("lev", "create_market", options)?;
    if accounts.system_program != solana_pubkey::pubkey!("11111111111111111111111111111111") {
        return Err(DecodeError::InvalidAddress);
    }
    let mut writer = Writer::new();
    writer.raw(&[103, 226, 97, 235, 200, 188, 251, 254]);
    args.write(&mut writer)?;
    let mut metas = vec![
        AccountMeta {
            pubkey: accounts.payer,
            is_signer: true,
            is_writable: true,
        },
        AccountMeta {
            pubkey: accounts.config,
            is_signer: false,
            is_writable: true,
        },
        AccountMeta {
            pubkey: accounts.admin_a,
            is_signer: options.admin_approval != AdminApproval::AdminB,
            is_writable: false,
        },
        AccountMeta {
            pubkey: accounts.admin_b,
            is_signer: options.admin_approval != AdminApproval::AdminA,
            is_writable: false,
        },
        AccountMeta {
            pubkey: accounts.market,
            is_signer: false,
            is_writable: true,
        },
        AccountMeta {
            pubkey: accounts.system_program,
            is_signer: false,
            is_writable: false,
        },
        AccountMeta {
            pubkey: accounts.event_authority,
            is_signer: false,
            is_writable: false,
        },
        AccountMeta {
            pubkey: accounts.program,
            is_signer: false,
            is_writable: false,
        },
    ];
    metas.extend_from_slice(&options.remaining_accounts);
    Ok(Instruction {
        program_id: *config.lev_program_id(),
        accounts: metas,
        data: writer.finish(),
    })
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CreateRulesetInstructionArgs {
    pub args: RuleSetArgs,
}
impl Wire for CreateRulesetInstructionArgs {
    fn read(reader: &mut Reader<'_>) -> Result<Self, DecodeError> {
        Ok(Self {
            args: RuleSetArgs::read(reader)?,
        })
    }
    fn write(&self, writer: &mut Writer) -> Result<(), DecodeError> {
        (self.args).write(writer)?;
        Ok(())
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CreateRulesetAccounts {
    pub payer: Pubkey,
    pub config: Pubkey,
    pub admin_a: Pubkey,
    pub admin_b: Pubkey,
    pub ruleset: Pubkey,
    pub system_program: Pubkey,
    pub event_authority: Pubkey,
    pub program: Pubkey,
}
pub fn build_create_ruleset_instruction(
    config: &DevelopmentConfig,
    accounts: &CreateRulesetAccounts,
    args: &CreateRulesetInstructionArgs,
    options: &BindingOptions,
) -> Result<Instruction, DecodeError> {
    validate_options("lev", "create_ruleset", options)?;
    if accounts.system_program != solana_pubkey::pubkey!("11111111111111111111111111111111") {
        return Err(DecodeError::InvalidAddress);
    }
    if options.admin_approval != AdminApproval::Both {
        return Err(DecodeError::InvalidValue);
    }
    let mut writer = Writer::new();
    writer.raw(&[123, 244, 242, 133, 232, 203, 73, 198]);
    args.write(&mut writer)?;
    let mut metas = vec![
        AccountMeta {
            pubkey: accounts.payer,
            is_signer: true,
            is_writable: true,
        },
        AccountMeta {
            pubkey: accounts.config,
            is_signer: false,
            is_writable: true,
        },
        AccountMeta {
            pubkey: accounts.admin_a,
            is_signer: options.admin_approval != AdminApproval::AdminB,
            is_writable: false,
        },
        AccountMeta {
            pubkey: accounts.admin_b,
            is_signer: options.admin_approval != AdminApproval::AdminA,
            is_writable: false,
        },
        AccountMeta {
            pubkey: accounts.ruleset,
            is_signer: false,
            is_writable: true,
        },
        AccountMeta {
            pubkey: accounts.system_program,
            is_signer: false,
            is_writable: false,
        },
        AccountMeta {
            pubkey: accounts.event_authority,
            is_signer: false,
            is_writable: false,
        },
        AccountMeta {
            pubkey: accounts.program,
            is_signer: false,
            is_writable: false,
        },
    ];
    metas.extend_from_slice(&options.remaining_accounts);
    Ok(Instruction {
        program_id: *config.lev_program_id(),
        accounts: metas,
        data: writer.finish(),
    })
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FailForViolationInstructionArgs {
    pub evidence_hash: [u8; 32],
}
impl Wire for FailForViolationInstructionArgs {
    fn read(reader: &mut Reader<'_>) -> Result<Self, DecodeError> {
        Ok(Self {
            evidence_hash: reader.array::<32>()?,
        })
    }
    fn write(&self, writer: &mut Writer) -> Result<(), DecodeError> {
        writer.raw(&self.evidence_hash);
        Ok(())
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FailForViolationAccounts {
    pub config: Pubkey,
    pub admin_a: Pubkey,
    pub admin_b: Pubkey,
    pub trading_account: Pubkey,
    pub wallet: Pubkey,
    pub sector_authority: Pubkey,
    pub vault_program: Pubkey,
    pub product_registry: Pubkey,
    pub vault_trader_state: Pubkey,
    pub event_authority: Pubkey,
    pub program: Pubkey,
}
pub fn build_fail_for_violation_instruction(
    config: &DevelopmentConfig,
    accounts: &FailForViolationAccounts,
    args: &FailForViolationInstructionArgs,
    options: &BindingOptions,
) -> Result<Instruction, DecodeError> {
    validate_options("lev", "fail_for_violation", options)?;
    if options.admin_approval != AdminApproval::Both {
        return Err(DecodeError::InvalidValue);
    }
    let mut writer = Writer::new();
    writer.raw(&[215, 146, 77, 206, 222, 132, 247, 211]);
    args.write(&mut writer)?;
    let mut metas = vec![
        AccountMeta {
            pubkey: accounts.config,
            is_signer: false,
            is_writable: false,
        },
        AccountMeta {
            pubkey: accounts.admin_a,
            is_signer: options.admin_approval != AdminApproval::AdminB,
            is_writable: false,
        },
        AccountMeta {
            pubkey: accounts.admin_b,
            is_signer: options.admin_approval != AdminApproval::AdminA,
            is_writable: false,
        },
        AccountMeta {
            pubkey: accounts.trading_account,
            is_signer: false,
            is_writable: true,
        },
        AccountMeta {
            pubkey: accounts.wallet,
            is_signer: false,
            is_writable: true,
        },
        AccountMeta {
            pubkey: accounts.sector_authority,
            is_signer: false,
            is_writable: false,
        },
        AccountMeta {
            pubkey: accounts.vault_program,
            is_signer: false,
            is_writable: false,
        },
        AccountMeta {
            pubkey: accounts.product_registry,
            is_signer: false,
            is_writable: false,
        },
        AccountMeta {
            pubkey: accounts.vault_trader_state,
            is_signer: false,
            is_writable: true,
        },
        AccountMeta {
            pubkey: accounts.event_authority,
            is_signer: false,
            is_writable: false,
        },
        AccountMeta {
            pubkey: accounts.program,
            is_signer: false,
            is_writable: false,
        },
    ];
    metas.extend_from_slice(&options.remaining_accounts);
    Ok(Instruction {
        program_id: *config.lev_program_id(),
        accounts: metas,
        data: writer.finish(),
    })
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FinalizePassInstructionArgs {}
impl Wire for FinalizePassInstructionArgs {
    fn read(_reader: &mut Reader<'_>) -> Result<Self, DecodeError> {
        Ok(Self {})
    }
    fn write(&self, _writer: &mut Writer) -> Result<(), DecodeError> {
        Ok(())
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FinalizePassAccounts {
    pub payer: Pubkey,
    pub trading_account: Pubkey,
    pub config: Pubkey,
    pub payout_tally: Pubkey,
    pub wallet: Pubkey,
    pub sector_authority: Pubkey,
    pub vault_program: Pubkey,
    pub product_registry: Pubkey,
    pub vault_trader_state: Pubkey,
    pub vault_state: Pubkey,
    pub payout_claim: Pubkey,
    pub system_program: Pubkey,
    pub event_authority: Pubkey,
    pub program: Pubkey,
}
pub fn build_finalize_pass_instruction(
    config: &DevelopmentConfig,
    accounts: &FinalizePassAccounts,
    args: &FinalizePassInstructionArgs,
    options: &BindingOptions,
) -> Result<Instruction, DecodeError> {
    validate_options("lev", "finalize_pass", options)?;
    if accounts.system_program != solana_pubkey::pubkey!("11111111111111111111111111111111") {
        return Err(DecodeError::InvalidAddress);
    }
    let mut writer = Writer::new();
    writer.raw(&[76, 227, 158, 191, 22, 76, 245, 13]);
    args.write(&mut writer)?;
    let mut metas = vec![
        AccountMeta {
            pubkey: accounts.payer,
            is_signer: true,
            is_writable: true,
        },
        AccountMeta {
            pubkey: accounts.trading_account,
            is_signer: false,
            is_writable: true,
        },
        AccountMeta {
            pubkey: accounts.config,
            is_signer: false,
            is_writable: true,
        },
        AccountMeta {
            pubkey: accounts.payout_tally,
            is_signer: false,
            is_writable: true,
        },
        AccountMeta {
            pubkey: accounts.wallet,
            is_signer: false,
            is_writable: true,
        },
        AccountMeta {
            pubkey: accounts.sector_authority,
            is_signer: false,
            is_writable: false,
        },
        AccountMeta {
            pubkey: accounts.vault_program,
            is_signer: false,
            is_writable: false,
        },
        AccountMeta {
            pubkey: accounts.product_registry,
            is_signer: false,
            is_writable: true,
        },
        AccountMeta {
            pubkey: accounts.vault_trader_state,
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
            pubkey: accounts.system_program,
            is_signer: false,
            is_writable: false,
        },
        AccountMeta {
            pubkey: accounts.event_authority,
            is_signer: false,
            is_writable: false,
        },
        AccountMeta {
            pubkey: accounts.program,
            is_signer: false,
            is_writable: false,
        },
    ];
    metas.extend_from_slice(&options.remaining_accounts);
    Ok(Instruction {
        program_id: *config.lev_program_id(),
        accounts: metas,
        data: writer.finish(),
    })
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HoldAccountInstructionArgs {
    pub evidence_hash: [u8; 32],
}
impl Wire for HoldAccountInstructionArgs {
    fn read(reader: &mut Reader<'_>) -> Result<Self, DecodeError> {
        Ok(Self {
            evidence_hash: reader.array::<32>()?,
        })
    }
    fn write(&self, writer: &mut Writer) -> Result<(), DecodeError> {
        writer.raw(&self.evidence_hash);
        Ok(())
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HoldAccountAccounts {
    pub evaluator: Pubkey,
    pub trading_account: Pubkey,
    pub wallet: Pubkey,
    pub config: Pubkey,
    pub event_authority: Pubkey,
    pub program: Pubkey,
}
pub fn build_hold_account_instruction(
    config: &DevelopmentConfig,
    accounts: &HoldAccountAccounts,
    args: &HoldAccountInstructionArgs,
    options: &BindingOptions,
) -> Result<Instruction, DecodeError> {
    validate_options("lev", "hold_account", options)?;
    let mut writer = Writer::new();
    writer.raw(&[107, 235, 144, 107, 148, 196, 229, 217]);
    args.write(&mut writer)?;
    let mut metas = vec![
        AccountMeta {
            pubkey: accounts.evaluator,
            is_signer: true,
            is_writable: false,
        },
        AccountMeta {
            pubkey: accounts.trading_account,
            is_signer: false,
            is_writable: true,
        },
        AccountMeta {
            pubkey: accounts.wallet,
            is_signer: false,
            is_writable: true,
        },
        AccountMeta {
            pubkey: accounts.config,
            is_signer: false,
            is_writable: false,
        },
        AccountMeta {
            pubkey: accounts.event_authority,
            is_signer: false,
            is_writable: false,
        },
        AccountMeta {
            pubkey: accounts.program,
            is_signer: false,
            is_writable: false,
        },
    ];
    metas.extend_from_slice(&options.remaining_accounts);
    Ok(Instruction {
        program_id: *config.lev_program_id(),
        accounts: metas,
        data: writer.finish(),
    })
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InitConfigInstructionArgs {
    pub args: InitConfigArgs,
}
impl Wire for InitConfigInstructionArgs {
    fn read(reader: &mut Reader<'_>) -> Result<Self, DecodeError> {
        Ok(Self {
            args: InitConfigArgs::read(reader)?,
        })
    }
    fn write(&self, writer: &mut Writer) -> Result<(), DecodeError> {
        (self.args).write(writer)?;
        Ok(())
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InitConfigAccounts {
    pub payer: Pubkey,
    pub sl8_admin: Pubkey,
    pub rov_admin: Pubkey,
    pub config: Pubkey,
    pub payout_tally: Pubkey,
    pub system_program: Pubkey,
}
pub fn build_init_config_instruction(
    config: &DevelopmentConfig,
    accounts: &InitConfigAccounts,
    args: &InitConfigInstructionArgs,
    options: &BindingOptions,
) -> Result<Instruction, DecodeError> {
    validate_options("lev", "init_config", options)?;
    if accounts.rov_admin != solana_pubkey::pubkey!("RovSQZxURnNgNkf7WkzRJTnhSBuN6tdfG2CQxp3rzKZ") {
        return Err(DecodeError::InvalidAddress);
    }
    if accounts.system_program != solana_pubkey::pubkey!("11111111111111111111111111111111") {
        return Err(DecodeError::InvalidAddress);
    }
    let mut writer = Writer::new();
    writer.raw(&[23, 235, 115, 232, 168, 96, 1, 231]);
    args.write(&mut writer)?;
    let mut metas = vec![
        AccountMeta {
            pubkey: accounts.payer,
            is_signer: true,
            is_writable: true,
        },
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
            pubkey: accounts.config,
            is_signer: false,
            is_writable: true,
        },
        AccountMeta {
            pubkey: accounts.payout_tally,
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
        program_id: *config.lev_program_id(),
        accounts: metas,
        data: writer.finish(),
    })
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OpenAccountInstructionArgs {
    pub tier_index: u8,
}
impl Wire for OpenAccountInstructionArgs {
    fn read(reader: &mut Reader<'_>) -> Result<Self, DecodeError> {
        Ok(Self {
            tier_index: reader.u8()?,
        })
    }
    fn write(&self, writer: &mut Writer) -> Result<(), DecodeError> {
        writer.u8(self.tier_index);
        Ok(())
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OpenAccountAccounts {
    pub trader: Pubkey,
    pub payer: Pubkey,
    pub config: Pubkey,
    pub ruleset: Pubkey,
    pub wallet: Pubkey,
    pub trading_account: Pubkey,
    pub sector_authority: Pubkey,
    pub vault_program: Pubkey,
    pub product_registry: Pubkey,
    pub vault_trader_state: Pubkey,
    pub vault_state: Pubkey,
    pub trader_token_account: Pubkey,
    pub mint: Pubkey,
    pub pool_token_account: Pubkey,
    pub vault_sl8_token_account: Pubkey,
    pub fee_token_account: Pubkey,
    pub token_program: Pubkey,
    pub system_program: Pubkey,
    pub event_authority: Pubkey,
    pub program: Pubkey,
}
pub fn build_open_account_instruction(
    config: &DevelopmentConfig,
    accounts: &OpenAccountAccounts,
    args: &OpenAccountInstructionArgs,
    options: &BindingOptions,
) -> Result<Instruction, DecodeError> {
    validate_options("lev", "open_account", options)?;
    if accounts.token_program
        != solana_pubkey::pubkey!("TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA")
    {
        return Err(DecodeError::InvalidAddress);
    }
    if accounts.system_program != solana_pubkey::pubkey!("11111111111111111111111111111111") {
        return Err(DecodeError::InvalidAddress);
    }
    let mut writer = Writer::new();
    writer.raw(&[101, 152, 91, 243, 176, 36, 189, 101]);
    args.write(&mut writer)?;
    let mut metas = vec![
        AccountMeta {
            pubkey: accounts.trader,
            is_signer: true,
            is_writable: true,
        },
        AccountMeta {
            pubkey: accounts.payer,
            is_signer: true,
            is_writable: true,
        },
        AccountMeta {
            pubkey: accounts.config,
            is_signer: false,
            is_writable: false,
        },
        AccountMeta {
            pubkey: accounts.ruleset,
            is_signer: false,
            is_writable: false,
        },
        AccountMeta {
            pubkey: accounts.wallet,
            is_signer: false,
            is_writable: true,
        },
        AccountMeta {
            pubkey: accounts.trading_account,
            is_signer: false,
            is_writable: true,
        },
        AccountMeta {
            pubkey: accounts.sector_authority,
            is_signer: false,
            is_writable: false,
        },
        AccountMeta {
            pubkey: accounts.vault_program,
            is_signer: false,
            is_writable: false,
        },
        AccountMeta {
            pubkey: accounts.product_registry,
            is_signer: false,
            is_writable: true,
        },
        AccountMeta {
            pubkey: accounts.vault_trader_state,
            is_signer: false,
            is_writable: true,
        },
        AccountMeta {
            pubkey: accounts.vault_state,
            is_signer: false,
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
            pubkey: accounts.vault_sl8_token_account,
            is_signer: false,
            is_writable: true,
        },
        AccountMeta {
            pubkey: accounts.fee_token_account,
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
        AccountMeta {
            pubkey: accounts.event_authority,
            is_signer: false,
            is_writable: false,
        },
        AccountMeta {
            pubkey: accounts.program,
            is_signer: false,
            is_writable: false,
        },
    ];
    metas.extend_from_slice(&options.remaining_accounts);
    Ok(Instruction {
        program_id: *config.lev_program_id(),
        accounts: metas,
        data: writer.finish(),
    })
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PostJournalInstructionArgs {
    pub batch_bytes: Vec<u8>,
}
impl Wire for PostJournalInstructionArgs {
    fn read(reader: &mut Reader<'_>) -> Result<Self, DecodeError> {
        Ok(Self {
            batch_bytes: reader.binding_bytes()?,
        })
    }
    fn write(&self, writer: &mut Writer) -> Result<(), DecodeError> {
        writer.bytes(&self.batch_bytes)?;
        Ok(())
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PostJournalAccounts {
    pub evaluator: Pubkey,
    pub trading_account: Pubkey,
    pub config: Pubkey,
    pub ruleset: Pubkey,
    pub event_authority: Pubkey,
    pub program: Pubkey,
}
pub fn build_post_journal_instruction(
    config: &DevelopmentConfig,
    accounts: &PostJournalAccounts,
    args: &PostJournalInstructionArgs,
    options: &BindingOptions,
) -> Result<Instruction, DecodeError> {
    validate_options("lev", "post_journal", options)?;
    let mut writer = Writer::new();
    writer.raw(&[214, 182, 154, 11, 239, 55, 174, 181]);
    args.write(&mut writer)?;
    let mut metas = vec![
        AccountMeta {
            pubkey: accounts.evaluator,
            is_signer: true,
            is_writable: true,
        },
        AccountMeta {
            pubkey: accounts.trading_account,
            is_signer: false,
            is_writable: true,
        },
        AccountMeta {
            pubkey: accounts.config,
            is_signer: false,
            is_writable: false,
        },
        AccountMeta {
            pubkey: accounts.ruleset,
            is_signer: false,
            is_writable: false,
        },
        AccountMeta {
            pubkey: accounts.event_authority,
            is_signer: false,
            is_writable: false,
        },
        AccountMeta {
            pubkey: accounts.program,
            is_signer: false,
            is_writable: false,
        },
    ];
    metas.extend_from_slice(&options.remaining_accounts);
    Ok(Instruction {
        program_id: *config.lev_program_id(),
        accounts: metas,
        data: writer.finish(),
    })
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RejectPassInstructionArgs {
    pub reason: u8,
}
impl Wire for RejectPassInstructionArgs {
    fn read(reader: &mut Reader<'_>) -> Result<Self, DecodeError> {
        Ok(Self {
            reason: reader.u8()?,
        })
    }
    fn write(&self, writer: &mut Writer) -> Result<(), DecodeError> {
        writer.u8(self.reason);
        Ok(())
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RejectPassAccounts {
    pub evaluator: Pubkey,
    pub trading_account: Pubkey,
    pub config: Pubkey,
    pub event_authority: Pubkey,
    pub program: Pubkey,
}
pub fn build_reject_pass_instruction(
    config: &DevelopmentConfig,
    accounts: &RejectPassAccounts,
    args: &RejectPassInstructionArgs,
    options: &BindingOptions,
) -> Result<Instruction, DecodeError> {
    validate_options("lev", "reject_pass", options)?;
    let mut writer = Writer::new();
    writer.raw(&[167, 170, 34, 88, 231, 141, 219, 228]);
    args.write(&mut writer)?;
    let mut metas = vec![
        AccountMeta {
            pubkey: accounts.evaluator,
            is_signer: true,
            is_writable: false,
        },
        AccountMeta {
            pubkey: accounts.trading_account,
            is_signer: false,
            is_writable: true,
        },
        AccountMeta {
            pubkey: accounts.config,
            is_signer: false,
            is_writable: false,
        },
        AccountMeta {
            pubkey: accounts.event_authority,
            is_signer: false,
            is_writable: false,
        },
        AccountMeta {
            pubkey: accounts.program,
            is_signer: false,
            is_writable: false,
        },
    ];
    metas.extend_from_slice(&options.remaining_accounts);
    Ok(Instruction {
        program_id: *config.lev_program_id(),
        accounts: metas,
        data: writer.finish(),
    })
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReleaseAccountInstructionArgs {}
impl Wire for ReleaseAccountInstructionArgs {
    fn read(_reader: &mut Reader<'_>) -> Result<Self, DecodeError> {
        Ok(Self {})
    }
    fn write(&self, _writer: &mut Writer) -> Result<(), DecodeError> {
        Ok(())
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReleaseAccountAccounts {
    pub trader: Pubkey,
    pub trading_account: Pubkey,
    pub wallet: Pubkey,
    pub config: Pubkey,
    pub sector_authority: Pubkey,
    pub vault_program: Pubkey,
    pub product_registry: Pubkey,
    pub vault_trader_state: Pubkey,
    pub event_authority: Pubkey,
    pub program: Pubkey,
}
pub fn build_release_account_instruction(
    config: &DevelopmentConfig,
    accounts: &ReleaseAccountAccounts,
    args: &ReleaseAccountInstructionArgs,
    options: &BindingOptions,
) -> Result<Instruction, DecodeError> {
    validate_options("lev", "release_account", options)?;
    let mut writer = Writer::new();
    writer.raw(&[137, 165, 86, 11, 198, 211, 78, 15]);
    args.write(&mut writer)?;
    let mut metas = vec![
        AccountMeta {
            pubkey: accounts.trader,
            is_signer: true,
            is_writable: false,
        },
        AccountMeta {
            pubkey: accounts.trading_account,
            is_signer: false,
            is_writable: true,
        },
        AccountMeta {
            pubkey: accounts.wallet,
            is_signer: false,
            is_writable: true,
        },
        AccountMeta {
            pubkey: accounts.config,
            is_signer: false,
            is_writable: false,
        },
        AccountMeta {
            pubkey: accounts.sector_authority,
            is_signer: false,
            is_writable: false,
        },
        AccountMeta {
            pubkey: accounts.vault_program,
            is_signer: false,
            is_writable: false,
        },
        AccountMeta {
            pubkey: accounts.product_registry,
            is_signer: false,
            is_writable: false,
        },
        AccountMeta {
            pubkey: accounts.vault_trader_state,
            is_signer: false,
            is_writable: true,
        },
        AccountMeta {
            pubkey: accounts.event_authority,
            is_signer: false,
            is_writable: false,
        },
        AccountMeta {
            pubkey: accounts.program,
            is_signer: false,
            is_writable: false,
        },
    ];
    metas.extend_from_slice(&options.remaining_accounts);
    Ok(Instruction {
        program_id: *config.lev_program_id(),
        accounts: metas,
        data: writer.finish(),
    })
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReleaseHoldInstructionArgs {}
impl Wire for ReleaseHoldInstructionArgs {
    fn read(_reader: &mut Reader<'_>) -> Result<Self, DecodeError> {
        Ok(Self {})
    }
    fn write(&self, _writer: &mut Writer) -> Result<(), DecodeError> {
        Ok(())
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReleaseHoldAccounts {
    pub config: Pubkey,
    pub admin_a: Pubkey,
    pub admin_b: Pubkey,
    pub trading_account: Pubkey,
    pub wallet: Pubkey,
    pub event_authority: Pubkey,
    pub program: Pubkey,
}
pub fn build_release_hold_instruction(
    config: &DevelopmentConfig,
    accounts: &ReleaseHoldAccounts,
    args: &ReleaseHoldInstructionArgs,
    options: &BindingOptions,
) -> Result<Instruction, DecodeError> {
    validate_options("lev", "release_hold", options)?;
    if options.admin_approval != AdminApproval::Both {
        return Err(DecodeError::InvalidValue);
    }
    let mut writer = Writer::new();
    writer.raw(&[106, 109, 70, 162, 197, 158, 92, 243]);
    args.write(&mut writer)?;
    let mut metas = vec![
        AccountMeta {
            pubkey: accounts.config,
            is_signer: false,
            is_writable: false,
        },
        AccountMeta {
            pubkey: accounts.admin_a,
            is_signer: options.admin_approval != AdminApproval::AdminB,
            is_writable: false,
        },
        AccountMeta {
            pubkey: accounts.admin_b,
            is_signer: options.admin_approval != AdminApproval::AdminA,
            is_writable: false,
        },
        AccountMeta {
            pubkey: accounts.trading_account,
            is_signer: false,
            is_writable: true,
        },
        AccountMeta {
            pubkey: accounts.wallet,
            is_signer: false,
            is_writable: true,
        },
        AccountMeta {
            pubkey: accounts.event_authority,
            is_signer: false,
            is_writable: false,
        },
        AccountMeta {
            pubkey: accounts.program,
            is_signer: false,
            is_writable: false,
        },
    ];
    metas.extend_from_slice(&options.remaining_accounts);
    Ok(Instruction {
        program_id: *config.lev_program_id(),
        accounts: metas,
        data: writer.finish(),
    })
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReportFailInstructionArgs {
    pub batch_bytes: Vec<u8>,
    pub reason: u8,
}
impl Wire for ReportFailInstructionArgs {
    fn read(reader: &mut Reader<'_>) -> Result<Self, DecodeError> {
        Ok(Self {
            batch_bytes: reader.binding_bytes()?,
            reason: reader.u8()?,
        })
    }
    fn write(&self, writer: &mut Writer) -> Result<(), DecodeError> {
        writer.bytes(&self.batch_bytes)?;
        writer.u8(self.reason);
        Ok(())
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReportFailAccounts {
    pub evaluator: Pubkey,
    pub trading_account: Pubkey,
    pub config: Pubkey,
    pub ruleset: Pubkey,
    pub wallet: Pubkey,
    pub sector_authority: Pubkey,
    pub vault_program: Pubkey,
    pub product_registry: Pubkey,
    pub vault_trader_state: Pubkey,
    pub event_authority: Pubkey,
    pub program: Pubkey,
}
pub fn build_report_fail_instruction(
    config: &DevelopmentConfig,
    accounts: &ReportFailAccounts,
    args: &ReportFailInstructionArgs,
    options: &BindingOptions,
) -> Result<Instruction, DecodeError> {
    validate_options("lev", "report_fail", options)?;
    let mut writer = Writer::new();
    writer.raw(&[191, 77, 20, 219, 252, 197, 100, 149]);
    args.write(&mut writer)?;
    let mut metas = vec![
        AccountMeta {
            pubkey: accounts.evaluator,
            is_signer: true,
            is_writable: true,
        },
        AccountMeta {
            pubkey: accounts.trading_account,
            is_signer: false,
            is_writable: true,
        },
        AccountMeta {
            pubkey: accounts.config,
            is_signer: false,
            is_writable: false,
        },
        AccountMeta {
            pubkey: accounts.ruleset,
            is_signer: false,
            is_writable: false,
        },
        AccountMeta {
            pubkey: accounts.wallet,
            is_signer: false,
            is_writable: true,
        },
        AccountMeta {
            pubkey: accounts.sector_authority,
            is_signer: false,
            is_writable: false,
        },
        AccountMeta {
            pubkey: accounts.vault_program,
            is_signer: false,
            is_writable: false,
        },
        AccountMeta {
            pubkey: accounts.product_registry,
            is_signer: false,
            is_writable: false,
        },
        AccountMeta {
            pubkey: accounts.vault_trader_state,
            is_signer: false,
            is_writable: true,
        },
        AccountMeta {
            pubkey: accounts.event_authority,
            is_signer: false,
            is_writable: false,
        },
        AccountMeta {
            pubkey: accounts.program,
            is_signer: false,
            is_writable: false,
        },
    ];
    metas.extend_from_slice(&options.remaining_accounts);
    Ok(Instruction {
        program_id: *config.lev_program_id(),
        accounts: metas,
        data: writer.finish(),
    })
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RequestAdvanceInstructionArgs {}
impl Wire for RequestAdvanceInstructionArgs {
    fn read(_reader: &mut Reader<'_>) -> Result<Self, DecodeError> {
        Ok(Self {})
    }
    fn write(&self, _writer: &mut Writer) -> Result<(), DecodeError> {
        Ok(())
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RequestAdvanceAccounts {
    pub trader: Pubkey,
    pub trading_account: Pubkey,
    pub wallet: Pubkey,
    pub config: Pubkey,
    pub sector_authority: Pubkey,
    pub vault_program: Pubkey,
    pub product_registry: Pubkey,
    pub vault_trader_state: Pubkey,
    pub event_authority: Pubkey,
    pub program: Pubkey,
}
pub fn build_request_advance_instruction(
    config: &DevelopmentConfig,
    accounts: &RequestAdvanceAccounts,
    args: &RequestAdvanceInstructionArgs,
    options: &BindingOptions,
) -> Result<Instruction, DecodeError> {
    validate_options("lev", "request_advance", options)?;
    let mut writer = Writer::new();
    writer.raw(&[30, 94, 222, 131, 223, 83, 0, 28]);
    args.write(&mut writer)?;
    let mut metas = vec![
        AccountMeta {
            pubkey: accounts.trader,
            is_signer: true,
            is_writable: false,
        },
        AccountMeta {
            pubkey: accounts.trading_account,
            is_signer: false,
            is_writable: true,
        },
        AccountMeta {
            pubkey: accounts.wallet,
            is_signer: false,
            is_writable: true,
        },
        AccountMeta {
            pubkey: accounts.config,
            is_signer: false,
            is_writable: false,
        },
        AccountMeta {
            pubkey: accounts.sector_authority,
            is_signer: false,
            is_writable: false,
        },
        AccountMeta {
            pubkey: accounts.vault_program,
            is_signer: false,
            is_writable: false,
        },
        AccountMeta {
            pubkey: accounts.product_registry,
            is_signer: false,
            is_writable: false,
        },
        AccountMeta {
            pubkey: accounts.vault_trader_state,
            is_signer: false,
            is_writable: true,
        },
        AccountMeta {
            pubkey: accounts.event_authority,
            is_signer: false,
            is_writable: false,
        },
        AccountMeta {
            pubkey: accounts.program,
            is_signer: false,
            is_writable: false,
        },
    ];
    metas.extend_from_slice(&options.remaining_accounts);
    Ok(Instruction {
        program_id: *config.lev_program_id(),
        accounts: metas,
        data: writer.finish(),
    })
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResetAccountInstructionArgs {
    pub prev_challenge_id: u64,
}
impl Wire for ResetAccountInstructionArgs {
    fn read(reader: &mut Reader<'_>) -> Result<Self, DecodeError> {
        Ok(Self {
            prev_challenge_id: reader.u64()?,
        })
    }
    fn write(&self, writer: &mut Writer) -> Result<(), DecodeError> {
        writer.u64(self.prev_challenge_id);
        Ok(())
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResetAccountAccounts {
    pub trader: Pubkey,
    pub payer: Pubkey,
    pub config: Pubkey,
    pub ruleset: Pubkey,
    pub wallet: Pubkey,
    pub prev_trading_account: Pubkey,
    pub trading_account: Pubkey,
    pub sector_authority: Pubkey,
    pub vault_program: Pubkey,
    pub product_registry: Pubkey,
    pub vault_trader_state: Pubkey,
    pub prev_vault_trader_state: Pubkey,
    pub vault_state: Pubkey,
    pub trader_token_account: Pubkey,
    pub mint: Pubkey,
    pub pool_token_account: Pubkey,
    pub vault_sl8_token_account: Pubkey,
    pub fee_token_account: Pubkey,
    pub token_program: Pubkey,
    pub system_program: Pubkey,
    pub event_authority: Pubkey,
    pub program: Pubkey,
}
pub fn build_reset_account_instruction(
    config: &DevelopmentConfig,
    accounts: &ResetAccountAccounts,
    args: &ResetAccountInstructionArgs,
    options: &BindingOptions,
) -> Result<Instruction, DecodeError> {
    validate_options("lev", "reset_account", options)?;
    if accounts.token_program
        != solana_pubkey::pubkey!("TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA")
    {
        return Err(DecodeError::InvalidAddress);
    }
    if accounts.system_program != solana_pubkey::pubkey!("11111111111111111111111111111111") {
        return Err(DecodeError::InvalidAddress);
    }
    let mut writer = Writer::new();
    writer.raw(&[17, 72, 171, 223, 38, 215, 14, 110]);
    args.write(&mut writer)?;
    let mut metas = vec![
        AccountMeta {
            pubkey: accounts.trader,
            is_signer: true,
            is_writable: true,
        },
        AccountMeta {
            pubkey: accounts.payer,
            is_signer: true,
            is_writable: true,
        },
        AccountMeta {
            pubkey: accounts.config,
            is_signer: false,
            is_writable: false,
        },
        AccountMeta {
            pubkey: accounts.ruleset,
            is_signer: false,
            is_writable: false,
        },
        AccountMeta {
            pubkey: accounts.wallet,
            is_signer: false,
            is_writable: true,
        },
        AccountMeta {
            pubkey: accounts.prev_trading_account,
            is_signer: false,
            is_writable: true,
        },
        AccountMeta {
            pubkey: accounts.trading_account,
            is_signer: false,
            is_writable: true,
        },
        AccountMeta {
            pubkey: accounts.sector_authority,
            is_signer: false,
            is_writable: false,
        },
        AccountMeta {
            pubkey: accounts.vault_program,
            is_signer: false,
            is_writable: false,
        },
        AccountMeta {
            pubkey: accounts.product_registry,
            is_signer: false,
            is_writable: true,
        },
        AccountMeta {
            pubkey: accounts.vault_trader_state,
            is_signer: false,
            is_writable: true,
        },
        AccountMeta {
            pubkey: accounts.prev_vault_trader_state,
            is_signer: false,
            is_writable: true,
        },
        AccountMeta {
            pubkey: accounts.vault_state,
            is_signer: false,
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
            pubkey: accounts.vault_sl8_token_account,
            is_signer: false,
            is_writable: true,
        },
        AccountMeta {
            pubkey: accounts.fee_token_account,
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
        AccountMeta {
            pubkey: accounts.event_authority,
            is_signer: false,
            is_writable: false,
        },
        AccountMeta {
            pubkey: accounts.program,
            is_signer: false,
            is_writable: false,
        },
    ];
    metas.extend_from_slice(&options.remaining_accounts);
    Ok(Instruction {
        program_id: *config.lev_program_id(),
        accounts: metas,
        data: writer.finish(),
    })
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SetEvaluatorInstructionArgs {
    pub new_key: Pubkey,
}
impl Wire for SetEvaluatorInstructionArgs {
    fn read(reader: &mut Reader<'_>) -> Result<Self, DecodeError> {
        Ok(Self {
            new_key: reader.pubkey()?,
        })
    }
    fn write(&self, writer: &mut Writer) -> Result<(), DecodeError> {
        writer.pubkey(self.new_key);
        Ok(())
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SetEvaluatorAccounts {
    pub config: Pubkey,
    pub admin_a: Pubkey,
    pub admin_b: Pubkey,
    pub event_authority: Pubkey,
    pub program: Pubkey,
}
pub fn build_set_evaluator_instruction(
    config: &DevelopmentConfig,
    accounts: &SetEvaluatorAccounts,
    args: &SetEvaluatorInstructionArgs,
    options: &BindingOptions,
) -> Result<Instruction, DecodeError> {
    validate_options("lev", "set_evaluator", options)?;
    if options.admin_approval != AdminApproval::Both {
        return Err(DecodeError::InvalidValue);
    }
    let mut writer = Writer::new();
    writer.raw(&[233, 46, 18, 129, 80, 34, 48, 235]);
    args.write(&mut writer)?;
    let mut metas = vec![
        AccountMeta {
            pubkey: accounts.config,
            is_signer: false,
            is_writable: true,
        },
        AccountMeta {
            pubkey: accounts.admin_a,
            is_signer: options.admin_approval != AdminApproval::AdminB,
            is_writable: false,
        },
        AccountMeta {
            pubkey: accounts.admin_b,
            is_signer: options.admin_approval != AdminApproval::AdminA,
            is_writable: false,
        },
        AccountMeta {
            pubkey: accounts.event_authority,
            is_signer: false,
            is_writable: false,
        },
        AccountMeta {
            pubkey: accounts.program,
            is_signer: false,
            is_writable: false,
        },
    ];
    metas.extend_from_slice(&options.remaining_accounts);
    Ok(Instruction {
        program_id: *config.lev_program_id(),
        accounts: metas,
        data: writer.finish(),
    })
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SetLimitsInstructionArgs {
    pub pass_delay_secs: u32,
    pub max_payout_per_window: u64,
    pub window_secs: u32,
}
impl Wire for SetLimitsInstructionArgs {
    fn read(reader: &mut Reader<'_>) -> Result<Self, DecodeError> {
        Ok(Self {
            pass_delay_secs: reader.u32()?,
            max_payout_per_window: reader.u64()?,
            window_secs: reader.u32()?,
        })
    }
    fn write(&self, writer: &mut Writer) -> Result<(), DecodeError> {
        writer.u32(self.pass_delay_secs);
        writer.u64(self.max_payout_per_window);
        writer.u32(self.window_secs);
        Ok(())
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SetLimitsAccounts {
    pub config: Pubkey,
    pub admin_a: Pubkey,
    pub admin_b: Pubkey,
    pub event_authority: Pubkey,
    pub program: Pubkey,
}
pub fn build_set_limits_instruction(
    config: &DevelopmentConfig,
    accounts: &SetLimitsAccounts,
    args: &SetLimitsInstructionArgs,
    options: &BindingOptions,
) -> Result<Instruction, DecodeError> {
    validate_options("lev", "set_limits", options)?;
    if options.admin_approval != AdminApproval::Both {
        return Err(DecodeError::InvalidValue);
    }
    let mut writer = Writer::new();
    writer.raw(&[207, 50, 250, 67, 211, 33, 70, 91]);
    args.write(&mut writer)?;
    let mut metas = vec![
        AccountMeta {
            pubkey: accounts.config,
            is_signer: false,
            is_writable: true,
        },
        AccountMeta {
            pubkey: accounts.admin_a,
            is_signer: options.admin_approval != AdminApproval::AdminB,
            is_writable: false,
        },
        AccountMeta {
            pubkey: accounts.admin_b,
            is_signer: options.admin_approval != AdminApproval::AdminA,
            is_writable: false,
        },
        AccountMeta {
            pubkey: accounts.event_authority,
            is_signer: false,
            is_writable: false,
        },
        AccountMeta {
            pubkey: accounts.program,
            is_signer: false,
            is_writable: false,
        },
    ];
    metas.extend_from_slice(&options.remaining_accounts);
    Ok(Instruction {
        program_id: *config.lev_program_id(),
        accounts: metas,
        data: writer.finish(),
    })
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SetPausedInstructionArgs {
    pub paused: bool,
}
impl Wire for SetPausedInstructionArgs {
    fn read(reader: &mut Reader<'_>) -> Result<Self, DecodeError> {
        Ok(Self {
            paused: reader.bool()?,
        })
    }
    fn write(&self, writer: &mut Writer) -> Result<(), DecodeError> {
        writer.bool(self.paused);
        Ok(())
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SetPausedAccounts {
    pub config: Pubkey,
    pub admin_a: Pubkey,
    pub admin_b: Pubkey,
    pub event_authority: Pubkey,
    pub program: Pubkey,
}
pub fn build_set_paused_instruction(
    config: &DevelopmentConfig,
    accounts: &SetPausedAccounts,
    args: &SetPausedInstructionArgs,
    options: &BindingOptions,
) -> Result<Instruction, DecodeError> {
    validate_options("lev", "set_paused", options)?;
    if !args.paused && options.admin_approval != AdminApproval::Both {
        return Err(DecodeError::InvalidValue);
    }
    let mut writer = Writer::new();
    writer.raw(&[91, 60, 125, 192, 176, 225, 166, 218]);
    args.write(&mut writer)?;
    let mut metas = vec![
        AccountMeta {
            pubkey: accounts.config,
            is_signer: false,
            is_writable: true,
        },
        AccountMeta {
            pubkey: accounts.admin_a,
            is_signer: options.admin_approval != AdminApproval::AdminB,
            is_writable: false,
        },
        AccountMeta {
            pubkey: accounts.admin_b,
            is_signer: options.admin_approval != AdminApproval::AdminA,
            is_writable: false,
        },
        AccountMeta {
            pubkey: accounts.event_authority,
            is_signer: false,
            is_writable: false,
        },
        AccountMeta {
            pubkey: accounts.program,
            is_signer: false,
            is_writable: false,
        },
    ];
    metas.extend_from_slice(&options.remaining_accounts);
    Ok(Instruction {
        program_id: *config.lev_program_id(),
        accounts: metas,
        data: writer.finish(),
    })
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TouchActivityInstructionArgs {}
impl Wire for TouchActivityInstructionArgs {
    fn read(_reader: &mut Reader<'_>) -> Result<Self, DecodeError> {
        Ok(Self {})
    }
    fn write(&self, _writer: &mut Writer) -> Result<(), DecodeError> {
        Ok(())
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TouchActivityAccounts {
    pub evaluator: Pubkey,
    pub trading_account: Pubkey,
    pub wallet: Pubkey,
    pub config: Pubkey,
    pub sector_authority: Pubkey,
    pub vault_program: Pubkey,
    pub product_registry: Pubkey,
    pub vault_trader_state: Pubkey,
    pub event_authority: Pubkey,
    pub program: Pubkey,
}
pub fn build_touch_activity_instruction(
    config: &DevelopmentConfig,
    accounts: &TouchActivityAccounts,
    args: &TouchActivityInstructionArgs,
    options: &BindingOptions,
) -> Result<Instruction, DecodeError> {
    validate_options("lev", "touch_activity", options)?;
    let mut writer = Writer::new();
    writer.raw(&[51, 242, 242, 164, 4, 213, 246, 52]);
    args.write(&mut writer)?;
    let mut metas = vec![
        AccountMeta {
            pubkey: accounts.evaluator,
            is_signer: true,
            is_writable: false,
        },
        AccountMeta {
            pubkey: accounts.trading_account,
            is_signer: false,
            is_writable: true,
        },
        AccountMeta {
            pubkey: accounts.wallet,
            is_signer: false,
            is_writable: true,
        },
        AccountMeta {
            pubkey: accounts.config,
            is_signer: false,
            is_writable: false,
        },
        AccountMeta {
            pubkey: accounts.sector_authority,
            is_signer: false,
            is_writable: false,
        },
        AccountMeta {
            pubkey: accounts.vault_program,
            is_signer: false,
            is_writable: false,
        },
        AccountMeta {
            pubkey: accounts.product_registry,
            is_signer: false,
            is_writable: false,
        },
        AccountMeta {
            pubkey: accounts.vault_trader_state,
            is_signer: false,
            is_writable: true,
        },
        AccountMeta {
            pubkey: accounts.event_authority,
            is_signer: false,
            is_writable: false,
        },
        AccountMeta {
            pubkey: accounts.program,
            is_signer: false,
            is_writable: false,
        },
    ];
    metas.extend_from_slice(&options.remaining_accounts);
    Ok(Instruction {
        program_id: *config.lev_program_id(),
        accounts: metas,
        data: writer.finish(),
    })
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnbanWalletInstructionArgs {
    pub trader: Pubkey,
}
impl Wire for UnbanWalletInstructionArgs {
    fn read(reader: &mut Reader<'_>) -> Result<Self, DecodeError> {
        Ok(Self {
            trader: reader.pubkey()?,
        })
    }
    fn write(&self, writer: &mut Writer) -> Result<(), DecodeError> {
        writer.pubkey(self.trader);
        Ok(())
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnbanWalletAccounts {
    pub config: Pubkey,
    pub admin_a: Pubkey,
    pub admin_b: Pubkey,
    pub wallet: Pubkey,
    pub event_authority: Pubkey,
    pub program: Pubkey,
}
pub fn build_unban_wallet_instruction(
    config: &DevelopmentConfig,
    accounts: &UnbanWalletAccounts,
    args: &UnbanWalletInstructionArgs,
    options: &BindingOptions,
) -> Result<Instruction, DecodeError> {
    validate_options("lev", "unban_wallet", options)?;
    if options.admin_approval != AdminApproval::Both {
        return Err(DecodeError::InvalidValue);
    }
    let mut writer = Writer::new();
    writer.raw(&[228, 241, 146, 40, 80, 77, 117, 20]);
    args.write(&mut writer)?;
    let mut metas = vec![
        AccountMeta {
            pubkey: accounts.config,
            is_signer: false,
            is_writable: false,
        },
        AccountMeta {
            pubkey: accounts.admin_a,
            is_signer: options.admin_approval != AdminApproval::AdminB,
            is_writable: false,
        },
        AccountMeta {
            pubkey: accounts.admin_b,
            is_signer: options.admin_approval != AdminApproval::AdminA,
            is_writable: false,
        },
        AccountMeta {
            pubkey: accounts.wallet,
            is_signer: false,
            is_writable: true,
        },
        AccountMeta {
            pubkey: accounts.event_authority,
            is_signer: false,
            is_writable: false,
        },
        AccountMeta {
            pubkey: accounts.program,
            is_signer: false,
            is_writable: false,
        },
    ];
    metas.extend_from_slice(&options.remaining_accounts);
    Ok(Instruction {
        program_id: *config.lev_program_id(),
        accounts: metas,
        data: writer.finish(),
    })
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UpdateMarketInstructionArgs {
    pub args: UpdateMarketArgs,
}
impl Wire for UpdateMarketInstructionArgs {
    fn read(reader: &mut Reader<'_>) -> Result<Self, DecodeError> {
        Ok(Self {
            args: UpdateMarketArgs::read(reader)?,
        })
    }
    fn write(&self, writer: &mut Writer) -> Result<(), DecodeError> {
        (self.args).write(writer)?;
        Ok(())
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UpdateMarketAccounts {
    pub config: Pubkey,
    pub admin_a: Pubkey,
    pub admin_b: Pubkey,
    pub market: Pubkey,
    pub event_authority: Pubkey,
    pub program: Pubkey,
}
pub fn build_update_market_instruction(
    config: &DevelopmentConfig,
    accounts: &UpdateMarketAccounts,
    args: &UpdateMarketInstructionArgs,
    options: &BindingOptions,
) -> Result<Instruction, DecodeError> {
    validate_options("lev", "update_market", options)?;
    let mut writer = Writer::new();
    writer.raw(&[153, 39, 2, 197, 179, 50, 199, 217]);
    args.write(&mut writer)?;
    let mut metas = vec![
        AccountMeta {
            pubkey: accounts.config,
            is_signer: false,
            is_writable: false,
        },
        AccountMeta {
            pubkey: accounts.admin_a,
            is_signer: options.admin_approval != AdminApproval::AdminB,
            is_writable: false,
        },
        AccountMeta {
            pubkey: accounts.admin_b,
            is_signer: options.admin_approval != AdminApproval::AdminA,
            is_writable: false,
        },
        AccountMeta {
            pubkey: accounts.market,
            is_signer: false,
            is_writable: true,
        },
        AccountMeta {
            pubkey: accounts.event_authority,
            is_signer: false,
            is_writable: false,
        },
        AccountMeta {
            pubkey: accounts.program,
            is_signer: false,
            is_writable: false,
        },
    ];
    metas.extend_from_slice(&options.remaining_accounts);
    Ok(Instruction {
        program_id: *config.lev_program_id(),
        accounts: metas,
        data: writer.finish(),
    })
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VetoPassInstructionArgs {}
impl Wire for VetoPassInstructionArgs {
    fn read(_reader: &mut Reader<'_>) -> Result<Self, DecodeError> {
        Ok(Self {})
    }
    fn write(&self, _writer: &mut Writer) -> Result<(), DecodeError> {
        Ok(())
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VetoPassAccounts {
    pub config: Pubkey,
    pub admin_a: Pubkey,
    pub admin_b: Pubkey,
    pub trading_account: Pubkey,
    pub event_authority: Pubkey,
    pub program: Pubkey,
}
pub fn build_veto_pass_instruction(
    config: &DevelopmentConfig,
    accounts: &VetoPassAccounts,
    args: &VetoPassInstructionArgs,
    options: &BindingOptions,
) -> Result<Instruction, DecodeError> {
    validate_options("lev", "veto_pass", options)?;
    if options.admin_approval != AdminApproval::Both {
        return Err(DecodeError::InvalidValue);
    }
    let mut writer = Writer::new();
    writer.raw(&[162, 201, 235, 138, 77, 64, 24, 70]);
    args.write(&mut writer)?;
    let mut metas = vec![
        AccountMeta {
            pubkey: accounts.config,
            is_signer: false,
            is_writable: false,
        },
        AccountMeta {
            pubkey: accounts.admin_a,
            is_signer: options.admin_approval != AdminApproval::AdminB,
            is_writable: false,
        },
        AccountMeta {
            pubkey: accounts.admin_b,
            is_signer: options.admin_approval != AdminApproval::AdminA,
            is_writable: false,
        },
        AccountMeta {
            pubkey: accounts.trading_account,
            is_signer: false,
            is_writable: true,
        },
        AccountMeta {
            pubkey: accounts.event_authority,
            is_signer: false,
            is_writable: false,
        },
        AccountMeta {
            pubkey: accounts.program,
            is_signer: false,
            is_writable: false,
        },
    ];
    metas.extend_from_slice(&options.remaining_accounts);
    Ok(Instruction {
        program_id: *config.lev_program_id(),
        accounts: metas,
        data: writer.finish(),
    })
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DecodedInstruction {
    BanWallet(Box<BanWalletInstructionArgs>),
    CancelPass(Box<CancelPassInstructionArgs>),
    CloseAccount(Box<CloseAccountInstructionArgs>),
    ConfirmPass(Box<ConfirmPassInstructionArgs>),
    CreateMarket(Box<CreateMarketInstructionArgs>),
    CreateRuleset(Box<CreateRulesetInstructionArgs>),
    FailForViolation(Box<FailForViolationInstructionArgs>),
    FinalizePass(Box<FinalizePassInstructionArgs>),
    HoldAccount(Box<HoldAccountInstructionArgs>),
    InitConfig(Box<InitConfigInstructionArgs>),
    OpenAccount(Box<OpenAccountInstructionArgs>),
    PostJournal(Box<PostJournalInstructionArgs>),
    RejectPass(Box<RejectPassInstructionArgs>),
    ReleaseAccount(Box<ReleaseAccountInstructionArgs>),
    ReleaseHold(Box<ReleaseHoldInstructionArgs>),
    ReportFail(Box<ReportFailInstructionArgs>),
    RequestAdvance(Box<RequestAdvanceInstructionArgs>),
    ResetAccount(Box<ResetAccountInstructionArgs>),
    SetEvaluator(Box<SetEvaluatorInstructionArgs>),
    SetLimits(Box<SetLimitsInstructionArgs>),
    SetPaused(Box<SetPausedInstructionArgs>),
    TouchActivity(Box<TouchActivityInstructionArgs>),
    UnbanWallet(Box<UnbanWalletInstructionArgs>),
    UpdateMarket(Box<UpdateMarketInstructionArgs>),
    VetoPass(Box<VetoPassInstructionArgs>),
}
pub fn decode_instruction(
    config: &DevelopmentConfig,
    program: &Pubkey,
    data: &[u8],
) -> Result<DecodedInstruction, DecodeError> {
    if program != config.lev_program_id() {
        return Err(DecodeError::WrongOwner);
    }
    let mut reader = Reader::new(data);
    let decoded = match reader.array::<8>()? {
        [149, 17, 211, 245, 234, 34, 216, 70] => {
            DecodedInstruction::BanWallet(Box::new(BanWalletInstructionArgs::read(&mut reader)?))
        }
        [136, 162, 112, 3, 11, 224, 120, 151] => {
            DecodedInstruction::CancelPass(Box::new(CancelPassInstructionArgs::read(&mut reader)?))
        }
        [125, 255, 149, 14, 110, 34, 72, 24] => DecodedInstruction::CloseAccount(Box::new(
            CloseAccountInstructionArgs::read(&mut reader)?,
        )),
        [164, 43, 219, 233, 11, 117, 244, 186] => DecodedInstruction::ConfirmPass(Box::new(
            ConfirmPassInstructionArgs::read(&mut reader)?,
        )),
        [103, 226, 97, 235, 200, 188, 251, 254] => DecodedInstruction::CreateMarket(Box::new(
            CreateMarketInstructionArgs::read(&mut reader)?,
        )),
        [123, 244, 242, 133, 232, 203, 73, 198] => DecodedInstruction::CreateRuleset(Box::new(
            CreateRulesetInstructionArgs::read(&mut reader)?,
        )),
        [215, 146, 77, 206, 222, 132, 247, 211] => DecodedInstruction::FailForViolation(Box::new(
            FailForViolationInstructionArgs::read(&mut reader)?,
        )),
        [76, 227, 158, 191, 22, 76, 245, 13] => DecodedInstruction::FinalizePass(Box::new(
            FinalizePassInstructionArgs::read(&mut reader)?,
        )),
        [107, 235, 144, 107, 148, 196, 229, 217] => DecodedInstruction::HoldAccount(Box::new(
            HoldAccountInstructionArgs::read(&mut reader)?,
        )),
        [23, 235, 115, 232, 168, 96, 1, 231] => {
            DecodedInstruction::InitConfig(Box::new(InitConfigInstructionArgs::read(&mut reader)?))
        }
        [101, 152, 91, 243, 176, 36, 189, 101] => DecodedInstruction::OpenAccount(Box::new(
            OpenAccountInstructionArgs::read(&mut reader)?,
        )),
        [214, 182, 154, 11, 239, 55, 174, 181] => DecodedInstruction::PostJournal(Box::new(
            PostJournalInstructionArgs::read(&mut reader)?,
        )),
        [167, 170, 34, 88, 231, 141, 219, 228] => {
            DecodedInstruction::RejectPass(Box::new(RejectPassInstructionArgs::read(&mut reader)?))
        }
        [137, 165, 86, 11, 198, 211, 78, 15] => DecodedInstruction::ReleaseAccount(Box::new(
            ReleaseAccountInstructionArgs::read(&mut reader)?,
        )),
        [106, 109, 70, 162, 197, 158, 92, 243] => DecodedInstruction::ReleaseHold(Box::new(
            ReleaseHoldInstructionArgs::read(&mut reader)?,
        )),
        [191, 77, 20, 219, 252, 197, 100, 149] => {
            DecodedInstruction::ReportFail(Box::new(ReportFailInstructionArgs::read(&mut reader)?))
        }
        [30, 94, 222, 131, 223, 83, 0, 28] => DecodedInstruction::RequestAdvance(Box::new(
            RequestAdvanceInstructionArgs::read(&mut reader)?,
        )),
        [17, 72, 171, 223, 38, 215, 14, 110] => DecodedInstruction::ResetAccount(Box::new(
            ResetAccountInstructionArgs::read(&mut reader)?,
        )),
        [233, 46, 18, 129, 80, 34, 48, 235] => DecodedInstruction::SetEvaluator(Box::new(
            SetEvaluatorInstructionArgs::read(&mut reader)?,
        )),
        [207, 50, 250, 67, 211, 33, 70, 91] => {
            DecodedInstruction::SetLimits(Box::new(SetLimitsInstructionArgs::read(&mut reader)?))
        }
        [91, 60, 125, 192, 176, 225, 166, 218] => {
            DecodedInstruction::SetPaused(Box::new(SetPausedInstructionArgs::read(&mut reader)?))
        }
        [51, 242, 242, 164, 4, 213, 246, 52] => DecodedInstruction::TouchActivity(Box::new(
            TouchActivityInstructionArgs::read(&mut reader)?,
        )),
        [228, 241, 146, 40, 80, 77, 117, 20] => DecodedInstruction::UnbanWallet(Box::new(
            UnbanWalletInstructionArgs::read(&mut reader)?,
        )),
        [153, 39, 2, 197, 179, 50, 199, 217] => DecodedInstruction::UpdateMarket(Box::new(
            UpdateMarketInstructionArgs::read(&mut reader)?,
        )),
        [162, 201, 235, 138, 77, 64, 24, 70] => {
            DecodedInstruction::VetoPass(Box::new(VetoPassInstructionArgs::read(&mut reader)?))
        }
        _ => return Err(DecodeError::InvalidDiscriminator),
    };
    reader.finish()?;
    Ok(decoded)
}
