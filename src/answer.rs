use crate::{InChIKey, PubchemCid, PubchemCidError, Qid};
use std::collections::{BTreeMap, BTreeSet};

/// A Wikidata item whose `P235` statement is a full InChIKey.
///
/// The item names a structure. Neither the item nor a spectral library hit on its key shows
/// that the compound occurs in a sample.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Chemical {
    /// The full InChIKey the item states.
    pub inchikey: InChIKey,
    /// The item.
    pub qid: Qid,
    /// The English label, absent when the item has none.
    pub label: Option<String>,
    /// Every PubChem CID the item states.
    pub pubchem_cids: BTreeSet<PubchemCid>,
}

/// An item as a store or a reply holds it, with its `P662` values not yet checked.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RawChemical {
    /// The English label, absent when the item has none.
    pub label: Option<String>,
    /// Every `P662` value the item states, as written.
    pub pubchem_cids: BTreeSet<String>,
}

/// An item of the key states a `P662` value that is no PubChem CID, so the key has no
/// answer. The other keys of a reply keep theirs.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error("{qid} states a malformed PubChem CID")]
pub struct MalformedCid {
    /// The item.
    pub qid: Qid,
    /// The malformed value.
    #[source]
    pub source: PubchemCidError,
}

/// Which items an InChIKey denotes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Answer {
    /// Exactly one item states the key.
    Matched(Chemical),
    /// Several items state the key. Every item is kept, ordered by QID.
    Ambiguous(Vec<Chemical>),
    /// No item states the key.
    NotFound,
}

impl Answer {
    /// Checks the `P662` values of a key's items and decides its answer.
    ///
    /// [`Lookup::parse`](crate::Lookup::parse) decides with this function, and a program
    /// that reads the items of a key from its own copy of Wikidata decides with it too.
    ///
    /// # Errors
    ///
    /// Returns a [`MalformedCid`] when a `P662` value is not a PubChem CID. It names the
    /// lowest QID with such a value, and its lowest such value in text order, so the error
    /// does not depend on the order a store returns its rows in.
    pub fn from_raw_items(
        inchikey: InChIKey,
        items: BTreeMap<Qid, RawChemical>,
    ) -> Result<Self, MalformedCid> {
        let mut chemicals = Vec::with_capacity(items.len());
        for (qid, raw) in items {
            let pubchem_cids = raw
                .pubchem_cids
                .iter()
                .map(|cid| cid.parse())
                .collect::<Result<_, _>>()
                .map_err(|source| MalformedCid { qid, source })?;
            chemicals.push(Chemical {
                inchikey,
                qid,
                label: raw.label,
                pubchem_cids,
            });
        }
        Ok(Self::from_items(chemicals))
    }

    /// Decides the answer for one key from items whose PubChem CIDs are already checked.
    #[must_use]
    pub fn from_items(mut items: Vec<Chemical>) -> Self {
        if items.len() > 1 {
            items.sort_by_key(|chemical| chemical.qid);
            Self::Ambiguous(items)
        } else {
            items.pop().map_or(Self::NotFound, Self::Matched)
        }
    }
}
