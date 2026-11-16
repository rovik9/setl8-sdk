use crate::Pubkey;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DecodeError {
    InvalidLength,
    InvalidDiscriminator,
    WrongOwner,
    InvalidAddress,
    InvalidBump,
    InvalidValue,
}

impl core::fmt::Display for DecodeError {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(formatter, "invalid protocol data: {self:?}")
    }
}

impl std::error::Error for DecodeError {}

pub(crate) struct Reader<'data> {
    data: &'data [u8],
    offset: usize,
}

impl<'data> Reader<'data> {
    pub(crate) fn new(data: &'data [u8]) -> Self {
        Self { data, offset: 0 }
    }

    fn take(&mut self, count: usize) -> Result<&'data [u8], DecodeError> {
        let end = self
            .offset
            .checked_add(count)
            .ok_or(DecodeError::InvalidLength)?;
        let value = self
            .data
            .get(self.offset..end)
            .ok_or(DecodeError::InvalidLength)?;
        self.offset = end;
        Ok(value)
    }

    pub(crate) fn array<const COUNT: usize>(&mut self) -> Result<[u8; COUNT], DecodeError> {
        self.take(COUNT)?
            .try_into()
            .map_err(|_| DecodeError::InvalidLength)
    }

    pub(crate) fn u8(&mut self) -> Result<u8, DecodeError> {
        Ok(self.array::<1>()?[0])
    }
    pub(crate) fn u16(&mut self) -> Result<u16, DecodeError> {
        Ok(u16::from_le_bytes(self.array()?))
    }
    pub(crate) fn u32(&mut self) -> Result<u32, DecodeError> {
        Ok(u32::from_le_bytes(self.array()?))
    }
    pub(crate) fn u64(&mut self) -> Result<u64, DecodeError> {
        Ok(u64::from_le_bytes(self.array()?))
    }
    pub(crate) fn i64(&mut self) -> Result<i64, DecodeError> {
        Ok(i64::from_le_bytes(self.array()?))
    }
    pub(crate) fn pubkey(&mut self) -> Result<Pubkey, DecodeError> {
        Ok(Pubkey::new_from_array(self.array()?))
    }
    pub(crate) fn bool(&mut self) -> Result<bool, DecodeError> {
        match self.u8()? {
            0 => Ok(false),
            1 => Ok(true),
            _ => Err(DecodeError::InvalidValue),
        }
    }

    pub(crate) fn bytes(&mut self) -> Result<Vec<u8>, DecodeError> {
        let count = usize::try_from(self.u32()?).map_err(|_| DecodeError::InvalidLength)?;
        Ok(self.take(count)?.to_vec())
    }

    pub(crate) fn finish(&self) -> Result<(), DecodeError> {
        if self.offset == self.data.len() {
            Ok(())
        } else {
            Err(DecodeError::InvalidLength)
        }
    }

    pub(crate) fn vector<Value>(
        &mut self,
        mut read: impl FnMut(&mut Self) -> Result<Value, DecodeError>,
    ) -> Result<Vec<Value>, DecodeError> {
        let count = self.u32()?;
        if count > 32 {
            return Err(DecodeError::InvalidLength);
        }
        (0..count).map(|_| read(self)).collect()
    }

    pub(crate) fn remaining(&self) -> &'data [u8] {
        &self.data[self.offset..]
    }
    pub(crate) fn binding_bytes(&mut self) -> Result<Vec<u8>, DecodeError> {
        let count = self.u32()?;
        if count > 8192 {
            return Err(DecodeError::InvalidLength);
        }
        Ok(self
            .take(usize::try_from(count).map_err(|_| DecodeError::InvalidLength)?)?
            .to_vec())
    }
}
