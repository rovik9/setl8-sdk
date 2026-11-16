use crate::journal::{FailReason, JournalBatch, JournalEvent};
use crate::journal_instructions_generated::*;
use crate::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum JournalTransactionFormat {
    Legacy,
    V0Lookup,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum JournalInstructionKind {
    PostJournal,
    ReportFail(FailReason),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct JournalInstructionAccounts {
    pub evaluator: Pubkey,
    pub trader: Pubkey,
    pub challenge_id: u64,
    pub ruleset_version: u16,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EvaluatorBatchInput {
    pub kind: JournalInstructionKind,
    pub batch_bytes: Vec<u8>,
    pub markets: Vec<u16>,
    pub cu_limit: u64,
    pub tx_format: JournalTransactionFormat,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EvaluatorBatchPlan {
    pub plan: UnsignedInstructionPlan,
    pub tx_format: JournalTransactionFormat,
}

pub fn build_evaluator_batch_plan(
    config: &DevelopmentConfig,
    accounts: &JournalInstructionAccounts,
    input: &EvaluatorBatchInput,
) -> Result<EvaluatorBatchPlan, DecodeError> {
    if input.cu_limit == 0
        || input.cu_limit > 1_400_000
        || input.markets.len() > 8
        || input.markets.windows(2).any(|pair| pair[0] >= pair[1])
    {
        return Err(DecodeError::InvalidValue);
    }
    let batch = JournalBatch::decode(&input.batch_bytes).map_err(|_| DecodeError::InvalidValue)?;
    for event in &batch.events {
        if let JournalEvent::Fill { market, .. }
        | JournalEvent::Close { market, .. }
        | JournalEvent::Fee { market, .. } = event
        {
            if !input.markets.contains(market) {
                return Err(DecodeError::InvalidValue);
            }
        }
    }
    let mut metas = vec![
        AccountMeta::new(accounts.evaluator, true),
        AccountMeta::new(
            derive_trading_account(config, &accounts.trader, accounts.challenge_id).0,
            false,
        ),
        AccountMeta::new_readonly(derive_sector_config(config).0, false),
        AccountMeta::new_readonly(derive_ruleset(config, accounts.ruleset_version).0, false),
    ];
    let discriminator = match input.kind {
        JournalInstructionKind::PostJournal => POST_JOURNAL_DISCRIMINATOR,
        JournalInstructionKind::ReportFail(_) => {
            metas.extend([
                AccountMeta::new(derive_wallet_profile(config, &accounts.trader).0, false),
                AccountMeta::new_readonly(derive_sector_authority(config).0, false),
                AccountMeta::new_readonly(*config.vault_program_id(), false),
                AccountMeta::new_readonly(derive_product_registry(config).0, false),
                AccountMeta::new(
                    derive_vault_trader_state(config, &accounts.trader, accounts.challenge_id).0,
                    false,
                ),
            ]);
            REPORT_FAIL_DISCRIMINATOR
        }
    };
    metas.extend([
        AccountMeta::new_readonly(derive_event_authority(config).0, false),
        AccountMeta::new_readonly(*config.lev_program_id(), false),
    ]);
    metas.extend(
        input
            .markets
            .iter()
            .map(|market| AccountMeta::new_readonly(derive_market(config, *market).0, false)),
    );
    let mut data = discriminator.to_vec();
    data.extend_from_slice(
        &u32::try_from(input.batch_bytes.len())
            .map_err(|_| DecodeError::InvalidLength)?
            .to_le_bytes(),
    );
    data.extend_from_slice(&input.batch_bytes);
    if let JournalInstructionKind::ReportFail(reason) = input.kind {
        data.push(reason.as_u8());
    }
    let limit = u32::try_from(input.cu_limit).map_err(|_| DecodeError::InvalidValue)?;
    let mut budget = vec![2];
    budget.extend_from_slice(&limit.to_le_bytes());
    Ok(EvaluatorBatchPlan {
        plan: UnsignedInstructionPlan {
            instructions: vec![
                Instruction {
                    program_id: solana_pubkey::pubkey!(
                        "ComputeBudget111111111111111111111111111111"
                    ),
                    accounts: vec![],
                    data: budget,
                },
                Instruction {
                    program_id: *config.lev_program_id(),
                    accounts: metas,
                    data,
                },
            ],
            required_signers: vec![accounts.evaluator],
            compute_unit_limit: limit,
        },
        tx_format: input.tx_format,
    })
}
