use std::fmt;
use std::num::NonZeroU64;
use std::str::FromStr;

/// An account's SteamID64. Its decimal text is the account key everywhere in the app.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SteamId(NonZeroU64);

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
#[error("Not a SteamID64")]
pub struct SteamIdError;

impl SteamId {
    #[must_use]
    pub fn get(self) -> u64 {
        self.0.get()
    }
}

impl fmt::Display for SteamId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl FromStr for SteamId {
    type Err = SteamIdError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        text.parse().map(Self).map_err(|_| SteamIdError)
    }
}
