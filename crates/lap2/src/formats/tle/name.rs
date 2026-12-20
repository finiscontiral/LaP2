use ref_cast::{RefCastCustom, ref_cast_custom};
use zerocopy::{Immutable, IntoBytes, KnownLayout, Unaligned};

use crate::{
    Error,
    error::{TleError, TleNameError},
};

#[derive(
    Debug, Clone, Copy, PartialEq, Eq, IntoBytes, Immutable, KnownLayout, Unaligned, RefCastCustom,
)]
#[repr(transparent)]
pub struct SatelliteName([u8; Self::LEN]);

impl SatelliteName {
    /// Expected length of the TLE line in bytes.
    pub const LEN: usize = 24;

    #[ref_cast_custom]
    fn from_bytes_unchecked(bytes: &[u8; Self::LEN]) -> &Self;

    pub fn parse(source: &[u8]) -> Result<&Self, Error> {
        let name: &[u8; Self::LEN] = source.try_into().map_err(|_| TleError::InvalidLength)?;
        Self::validate(name)?;
        Ok(Self::from_bytes_unchecked(name))
    }

    pub(crate) fn validate(line: &[u8; Self::LEN]) -> Result<(), TleError> {
        if line
            .iter()
            .fold(true, |acc, &b| acc & (b.wrapping_sub(0x20) < 0x5f))
        {
            return Ok(());
        }

        let active = Self::active_bytes(line);
        if let Some((idx, &found)) = active
            .iter()
            .enumerate()
            .find(|(_, b)| b.wrapping_sub(0x20) >= 0x5F)
        {
            return Err(if found >= 0x80 {
                TleNameError::NotAscii { idx, found }
            } else {
                TleNameError::FoundControlCharacter { idx, found }
            }
            .into());
        }

        Ok(())
    }

    fn trimmed_str(&self) -> Result<&str, core::str::Utf8Error> {
        core::str::from_utf8(Self::active_bytes(&self.0))
    }

    fn active_bytes(line: &[u8]) -> &[u8] {
        let end = line
            .iter()
            .rposition(|&b| b != b' ' && b != b'\0')
            .map_or(0, |pos| pos + 1);
        &line[..end]
    }
}

impl core::fmt::Display for SatelliteName {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let s = self.trimmed_str().map_err(|_| core::fmt::Error)?;
        f.write_str(s)
    }
}
