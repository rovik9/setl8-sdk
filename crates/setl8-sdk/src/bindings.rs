use crate::wire::Reader;
use crate::{AccountMeta, DecodeError, Pubkey};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AdminApproval {
    #[default]
    Both,
    AdminA,
    AdminB,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BindingOptions {
    pub admin_approval: AdminApproval,
    pub remaining_accounts: Vec<AccountMeta>,
}

pub(crate) fn validate_options(
    program: &str,
    method: &str,
    options: &BindingOptions,
) -> Result<(), DecodeError> {
    let remaining = &options.remaining_accounts;
    match (program, method) {
        ("lev", "post_journal" | "report_fail") => {
            if remaining.len() > 8
                || remaining
                    .iter()
                    .any(|meta| meta.is_writable || meta.is_signer)
            {
                return Err(DecodeError::InvalidValue);
            }
        }
        ("vault", "settle_claims") => {
            if remaining.is_empty()
                || remaining.len() > 18
                || !remaining.len().is_multiple_of(3)
                || remaining
                    .iter()
                    .any(|meta| !meta.is_writable || meta.is_signer)
            {
                return Err(DecodeError::InvalidValue);
            }
        }
        _ if !remaining.is_empty() => return Err(DecodeError::InvalidValue),
        _ => {}
    }
    Ok(())
}

pub(crate) trait Wire: Sized {
    fn read(reader: &mut Reader<'_>) -> Result<Self, DecodeError>;
    fn write(&self, writer: &mut Writer) -> Result<(), DecodeError>;
}

pub(crate) struct Writer(Vec<u8>);
impl Writer {
    pub(crate) fn new() -> Self {
        Self(Vec::new())
    }
    pub(crate) fn raw(&mut self, value: &[u8]) {
        self.0.extend_from_slice(value);
    }
    pub(crate) fn u8(&mut self, value: u8) {
        self.0.push(value);
    }
    pub(crate) fn u16(&mut self, value: u16) {
        self.raw(&value.to_le_bytes());
    }
    pub(crate) fn u32(&mut self, value: u32) {
        self.raw(&value.to_le_bytes());
    }
    pub(crate) fn u64(&mut self, value: u64) {
        self.raw(&value.to_le_bytes());
    }
    pub(crate) fn i64(&mut self, value: i64) {
        self.raw(&value.to_le_bytes());
    }
    pub(crate) fn bool(&mut self, value: bool) {
        self.u8(u8::from(value));
    }
    pub(crate) fn pubkey(&mut self, value: Pubkey) {
        self.raw(value.as_ref());
    }
    pub(crate) fn count(&mut self, count: usize) -> Result<(), DecodeError> {
        if count > 32 {
            return Err(DecodeError::InvalidLength);
        }
        self.u32(u32::try_from(count).map_err(|_| DecodeError::InvalidLength)?);
        Ok(())
    }
    pub(crate) fn bytes(&mut self, value: &[u8]) -> Result<(), DecodeError> {
        if value.len() > 8192 {
            return Err(DecodeError::InvalidLength);
        }
        self.u32(u32::try_from(value.len()).map_err(|_| DecodeError::InvalidLength)?);
        self.raw(value);
        Ok(())
    }
    pub(crate) fn finish(self) -> Vec<u8> {
        self.0
    }
}
