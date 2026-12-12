use crate::{Answer, Chemical, InChIKey, PubchemCidError, Qid};
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::LazyLock,
};
use wikidata_lookup::{Fields, Items, ValueLookup};

const SELECTION: &str = "?item wdt:P235 ?key";
const LABEL: &str = "label";
const PUBCHEM_CID: &str = "P662";

static FIELDS: LazyLock<Fields> = LazyLock::new(|| {
    let mut fields = Fields::default();
    fields
        .add_pattern(
            LABEL,
            r#"?item rdfs:label ?value . FILTER(LANG(?value) = "en")"#,
        )
        .expect("label is a field name");
    fields
        .add_property(PUBCHEM_CID)
        .expect("P662 is a property identifier");
    fields
});

/// Why a reply cannot be used. One failure rejects the whole reply.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum ReplyError {
    /// The reply fails the strict check of `wikidata-lookup`, for example because it lacks a
    /// requested key or names an item with an invalid QID.
    #[error(transparent)]
    Lookup(#[from] wikidata_lookup::ReplyError),
    /// An item has several English labels.
    #[error("the reply gives {qid} several English labels for {inchikey}")]
    ConflictingLabels {
        /// The key whose item it is.
        inchikey: InChIKey,
        /// The item.
        qid: Qid,
    },
}

/// An item of the key states a `P662` value that is no PubChem CID, so the key has no
/// answer. The other keys of the reply keep theirs.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error("{qid} states a malformed PubChem CID")]
pub struct MalformedCid {
    /// The item.
    pub qid: Qid,
    /// The malformed value.
    #[source]
    pub source: PubchemCidError,
}

/// A lookup of the Wikidata items that state full InChIKeys with `P235`, with their English
/// label and PubChem CIDs.
#[derive(Clone, Debug)]
pub struct Lookup<'keys> {
    keys: BTreeMap<&'keys str, InChIKey>,
    lookup: ValueLookup<'keys>,
}

impl<'keys> Lookup<'keys> {
    /// Prepares a lookup of `keys`.
    pub fn new(keys: impl IntoIterator<Item = &'keys InChIKey>) -> Self {
        let keys: BTreeMap<_, _> = keys.into_iter().map(|key| (key.as_str(), *key)).collect();
        let lookup = ValueLookup::new(keys.keys().copied(), SELECTION, &FIELDS);
        Self { keys, lookup }
    }

    /// The SPARQL query to send. Wikidata answers it in the SPARQL JSON results format.
    #[must_use]
    pub fn query(&self) -> &str {
        self.lookup.query()
    }

    /// Reads the reply to [`Self::query`], with an answer for every requested key.
    ///
    /// # Errors
    ///
    /// Returns a [`ReplyError`] when the reply fails the check of `wikidata-lookup` or gives
    /// an item several English labels, so no answer of the reply is used. A malformed PubChem
    /// CID refuses only its key, as a [`MalformedCid`] in place of its answer.
    pub fn parse(
        &self,
        reply: &serde_json::Value,
    ) -> Result<BTreeMap<InChIKey, Result<Answer, MalformedCid>>, ReplyError> {
        self.lookup
            .parse(reply)?
            .into_iter()
            .map(|(key, items)| {
                let inchikey = self.keys[key];
                Ok((inchikey, answer(inchikey, items)?))
            })
            .collect()
    }
}

fn answer(inchikey: InChIKey, items: Items) -> Result<Result<Answer, MalformedCid>, ReplyError> {
    let mut chemicals = Vec::with_capacity(items.len());
    let mut malformed = None;
    for (qid, mut values) in items {
        let mut labels = values.remove(LABEL).unwrap_or_default().into_iter();
        let label = labels.next();
        if labels.next().is_some() {
            return Err(ReplyError::ConflictingLabels { inchikey, qid });
        }
        let pubchem_cids = values
            .remove(PUBCHEM_CID)
            .unwrap_or_default()
            .iter()
            .map(|cid| cid.parse())
            .collect::<Result<BTreeSet<_>, _>>();
        match pubchem_cids {
            Ok(pubchem_cids) => chemicals.push(Chemical {
                inchikey,
                qid,
                label,
                pubchem_cids,
            }),
            Err(source) => {
                malformed.get_or_insert(MalformedCid { qid, source });
            }
        }
    }
    Ok(malformed.map_or_else(|| Ok(Answer::from_items(chemicals)), Err))
}
