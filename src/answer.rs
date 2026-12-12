use crate::{InChIKey, PubchemCid, Qid};
use std::collections::BTreeSet;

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
    /// Decides the answer for one key from the items that state it.
    ///
    /// [`Lookup::parse`](crate::Lookup::parse) decides with this function, and a program
    /// that reads the items of a key from its own copy of Wikidata decides with it too.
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
