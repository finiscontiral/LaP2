use ref_cast::{RefCastCustom, ref_cast_custom};
use zerocopy::{Immutable, IntoBytes, KnownLayout, Unaligned};

use crate::{
    Error,
    error::{TleError, TleNameError},
};

#[derive(
    Clone, Copy, PartialEq, Eq, IntoBytes, Immutable, KnownLayout, Unaligned, RefCastCustom,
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
        if line.iter().fold(true, |acc, &b| acc & is_name_byte(b)) {
            return Ok(());
        }

        let active = Self::active_bytes(line);
        if let Some((idx, &found)) = active.iter().enumerate().find(|(_, b)| !is_name_byte(**b)) {
            return Err(if found >= 0x80 {
                TleNameError::NotAscii { idx, found }
            } else {
                TleNameError::FoundControlCharacter { idx, found }
            }
            .into());
        }

        Ok(())
    }

    pub fn as_str(&self) -> &str {
        core::str::from_utf8(Self::active_bytes(&self.0))
            .expect("SatelliteName invariant: validated printable ASCII")
    }

    fn active_bytes(line: &[u8]) -> &[u8] {
        let end = line
            .iter()
            .rposition(|&b| b != b' ' && b != b'\0')
            .map_or(0, |pos| pos + 1);
        &line[..end]
    }
}

const fn is_name_byte(b: u8) -> bool {
    matches!(b, 0x20..=0x7E)
}

impl core::fmt::Display for SatelliteName {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.pad(self.as_str())
    }
}

impl core::fmt::Debug for SatelliteName {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_tuple("SatelliteName")
            .field(&self.as_str())
            .finish()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::formats::tle::tests::SAMPLE_TLE_NAME;

    #[test]
    fn test_debug() {
        let mut source = [b' '; SatelliteName::LEN];
        source[..SAMPLE_TLE_NAME.len()].copy_from_slice(SAMPLE_TLE_NAME.as_bytes());
        let name = SatelliteName::parse(&source).expect("Failed to parse SatelliteName");
        assert_eq!(format!("{name:?}"), "SatelliteName(\"ISS (ZARYA)\")");
    }
}
