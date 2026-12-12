use core::{fmt, num::NonZeroU64, str::FromStr};

/// A PubChem compound identifier, the value of Wikidata's `P662`.
///
/// It is a positive integer written in decimal digits, without a sign or a leading zero.
/// Identifiers order by their number.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PubchemCid(NonZeroU64);

impl PubchemCid {
    /// The identifier as a number.
    #[must_use]
    pub const fn get(self) -> u64 {
        self.0.get()
    }
}

/// The text is not a PubChem CID.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error("{0:?} is not a PubChem CID")]
pub struct PubchemCidError(pub String);

impl FromStr for PubchemCid {
    type Err = PubchemCidError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        if text.starts_with('0') || !text.bytes().all(|byte| byte.is_ascii_digit()) {
            return Err(PubchemCidError(text.to_owned()));
        }
        text.parse()
            .map(Self)
            .map_err(|_| PubchemCidError(text.to_owned()))
    }
}

impl fmt::Display for PubchemCid {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(formatter)
    }
}
