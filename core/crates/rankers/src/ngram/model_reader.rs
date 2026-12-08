use anyhow::Context;

pub(super) struct ModelReader<'a> {
    data: &'a [u8],
    position: usize,
}

impl<'a> ModelReader<'a> {
    pub(super) fn new(data: &'a [u8]) -> Self {
        Self { data, position: 0 }
    }

    pub(super) fn read_exact(&mut self, length: usize) -> anyhow::Result<&'a [u8]> {
        let end = self
            .position
            .checked_add(length)
            .context("n-gram model offset overflow")?;
        let value = self
            .data
            .get(self.position..end)
            .context("n-gram model is truncated")?;
        self.position = end;
        Ok(value)
    }

    pub(super) fn read_u16(&mut self) -> anyhow::Result<u16> {
        Ok(u16::from_be_bytes(self.read_exact(2)?.try_into().unwrap()))
    }

    pub(super) fn read_u32(&mut self) -> anyhow::Result<u32> {
        Ok(u32::from_be_bytes(self.read_exact(4)?.try_into().unwrap()))
    }

    pub(super) fn is_empty(&self) -> bool {
        self.position == self.data.len()
    }

    pub(super) fn remaining(&self) -> usize {
        self.data.len() - self.position
    }
}
