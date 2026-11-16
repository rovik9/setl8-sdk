use crate::{DevelopmentConfig, Instruction, Pubkey};
use solana_address_lookup_table_interface::state::AddressLookupTable;
use solana_hash::Hash;
use solana_message::{v0, AddressLookupTableAccount, Message, VersionedMessage};
use std::collections::BTreeSet;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TransactionFormat {
    Legacy,
    V0,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LookupTableInput {
    pub address: Pubkey,
    pub owner: Pubkey,
    pub data: Vec<u8>,
    pub observed_slot: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnsignedTransactionInput {
    pub fee_payer: Pubkey,
    pub recent_blockhash: [u8; 32],
    pub instructions: Vec<Instruction>,
    pub compute_unit_limit: u32,
    pub priority_fee_micro_lamports: Option<u64>,
    pub format: TransactionFormat,
    pub lookup_tables: Vec<LookupTableInput>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnsignedTransactionResult {
    pub message: VersionedMessage,
    pub serialized_message: Vec<u8>,
    pub unsigned_transaction: Vec<u8>,
    pub required_signers: Vec<Pubkey>,
    pub transaction_size: usize,
    pub compute_unit_limit: u32,
    pub format: TransactionFormat,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TransactionBuildError {
    InvalidInput,
    InvalidLookup,
    CompileFailed,
    TooLarge(usize),
}
impl core::fmt::Display for TransactionBuildError {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(formatter, "transaction construction failed: {self:?}")
    }
}
impl std::error::Error for TransactionBuildError {}

pub fn decode_lookup_table(
    input: &LookupTableInput,
) -> Result<AddressLookupTableAccount, TransactionBuildError> {
    let owner = solana_pubkey::pubkey!("AddressLookupTab1e1111111111111111111111111");
    if input.owner != owner
        || input.data.len() < 56
        || input.data.len() > 56 + 256 * 32
        || !(input.data.len() - 56).is_multiple_of(32)
        || input.observed_slot > 9_007_199_254_740_991
    {
        return Err(TransactionBuildError::InvalidLookup);
    }
    let table = AddressLookupTable::deserialize(&input.data)
        .map_err(|_| TransactionBuildError::InvalidLookup)?;
    if table.meta.deactivation_slot != u64::MAX
        || table.meta.last_extended_slot >= input.observed_slot
        || usize::from(table.meta.last_extended_slot_start_index) > table.addresses.len()
    {
        return Err(TransactionBuildError::InvalidLookup);
    }
    Ok(AddressLookupTableAccount {
        key: input.address,
        addresses: table.addresses.into_owned(),
    })
}

pub fn compile_unsigned_transaction(
    _config: &DevelopmentConfig,
    input: &UnsignedTransactionInput,
) -> Result<UnsignedTransactionResult, TransactionBuildError> {
    compile_transaction(input)
}

pub(crate) fn compile_transaction(
    input: &UnsignedTransactionInput,
) -> Result<UnsignedTransactionResult, TransactionBuildError> {
    let budget_program = solana_pubkey::pubkey!("ComputeBudget111111111111111111111111111111");
    if input.compute_unit_limit == 0
        || input.compute_unit_limit > 1_400_000
        || input.instructions.is_empty()
        || input.instructions.len() > 256
        || input.instructions.iter().any(|instruction| {
            instruction.program_id == budget_program
                || instruction.accounts.len() > 256
                || instruction.data.len() > 8192
        })
    {
        return Err(TransactionBuildError::InvalidInput);
    }
    match input.format {
        TransactionFormat::Legacy if !input.lookup_tables.is_empty() => {
            return Err(TransactionBuildError::InvalidInput)
        }
        TransactionFormat::V0 if input.lookup_tables.is_empty() => {
            return Err(TransactionBuildError::InvalidInput)
        }
        _ => {}
    }
    let mut table_keys = BTreeSet::new();
    let tables = input
        .lookup_tables
        .iter()
        .map(|table| {
            if !table_keys.insert(table.address) {
                return Err(TransactionBuildError::InvalidLookup);
            }
            decode_lookup_table(table)
        })
        .collect::<Result<Vec<_>, _>>()?;
    let mut budget = vec![2];
    budget.extend_from_slice(&input.compute_unit_limit.to_le_bytes());
    let mut instructions = vec![Instruction {
        program_id: budget_program,
        accounts: vec![],
        data: budget,
    }];
    if let Some(price) = input.priority_fee_micro_lamports {
        let mut data = vec![3];
        data.extend_from_slice(&price.to_le_bytes());
        instructions.push(Instruction {
            program_id: budget_program,
            accounts: vec![],
            data,
        });
    }
    instructions.extend_from_slice(&input.instructions);
    let mut unique = BTreeSet::from([input.fee_payer]);
    let mut signers = BTreeSet::from([input.fee_payer]);
    for instruction in &instructions {
        unique.insert(instruction.program_id);
        for meta in &instruction.accounts {
            unique.insert(meta.pubkey);
            if meta.is_signer {
                signers.insert(meta.pubkey);
            }
        }
    }
    if unique.len() > 256 || signers.len() > 127 {
        return Err(TransactionBuildError::InvalidInput);
    }
    let blockhash = Hash::new_from_array(input.recent_blockhash);
    let message = match input.format {
        TransactionFormat::Legacy => VersionedMessage::Legacy(Message::new_with_blockhash(
            &instructions,
            Some(&input.fee_payer),
            &blockhash,
        )),
        TransactionFormat::V0 => {
            let message =
                v0::Message::try_compile(&input.fee_payer, &instructions, &tables, blockhash)
                    .map_err(|_| TransactionBuildError::CompileFailed)?;
            if message.address_table_lookups.is_empty() {
                return Err(TransactionBuildError::InvalidLookup);
            }
            VersionedMessage::V0(message)
        }
    };
    message
        .sanitize()
        .map_err(|_| TransactionBuildError::CompileFailed)?;
    let serialized_message =
        bincode::serialize(&message).map_err(|_| TransactionBuildError::CompileFailed)?;
    let count = message.header().num_required_signatures;
    let required_signers = message.static_account_keys()[..usize::from(count)].to_vec();
    let mut unsigned_transaction = vec![count];
    unsigned_transaction.resize(1 + usize::from(count) * 64, 0);
    unsigned_transaction.extend_from_slice(&serialized_message);
    let transaction_size = unsigned_transaction.len();
    if transaction_size > 1232 {
        return Err(TransactionBuildError::TooLarge(transaction_size));
    }
    Ok(UnsignedTransactionResult {
        message,
        serialized_message,
        unsigned_transaction,
        required_signers,
        transaction_size,
        compute_unit_limit: input.compute_unit_limit,
        format: input.format,
    })
}

pub fn compile_evaluator_batch(
    config: &DevelopmentConfig,
    accounts: &crate::JournalInstructionAccounts,
    batch: &crate::EvaluatorBatchInput,
    recent_blockhash: [u8; 32],
    priority_fee_micro_lamports: Option<u64>,
    lookup_tables: Vec<LookupTableInput>,
) -> Result<UnsignedTransactionResult, TransactionBuildError> {
    let plan = crate::build_evaluator_batch_plan(config, accounts, batch)
        .map_err(|_| TransactionBuildError::InvalidInput)?;
    compile_unsigned_transaction(
        config,
        &UnsignedTransactionInput {
            fee_payer: accounts.evaluator,
            recent_blockhash,
            instructions: plan.plan.instructions[1..].to_vec(),
            compute_unit_limit: plan.plan.compute_unit_limit,
            priority_fee_micro_lamports,
            format: match plan.tx_format {
                crate::JournalTransactionFormat::Legacy => TransactionFormat::Legacy,
                crate::JournalTransactionFormat::V0Lookup => TransactionFormat::V0,
            },
            lookup_tables,
        },
    )
}
