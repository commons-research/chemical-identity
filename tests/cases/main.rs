//! Runs every row of the case table, and the reply Wikidata gave to the query this crate builds.

mod table;

use chemical_identity::{
    Answer, Chemical, InChIKey, Lookup, MalformedCid, PubchemCid, PubchemCidError, Qid,
    RawChemical, ReplyError,
};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use table::{CASES, CIDS, CIDS_IN_ORDER, Case, Expected, Item, RAW_CASES, STORE_CASES};

const ENTITY: &str = "http://www.wikidata.org/entity/";

fn inchikey(text: &str) -> InChIKey {
    text.parse().expect("a case key is a full InChIKey")
}

/// Percent-encodes `text` as SPARQL's `ENCODE_FOR_URI` does.
fn encode_for_uri(text: &str) -> String {
    text.bytes()
        .map(|byte| {
            if byte.is_ascii_alphanumeric() || b"-_.~".contains(&byte) {
                char::from(byte).to_string()
            } else {
                format!("%{byte:02X}")
            }
        })
        .collect()
}

/// The reply the Wikidata Query Service gives to the lookup of the case's keys.
fn reply(case: &Case) -> Value {
    let mut keys: BTreeSet<&str> = case
        .keys
        .iter()
        .filter(|key| !case.absent.contains(key))
        .copied()
        .collect();
    keys.extend(case.rows.iter().map(|row| row.key));
    let bindings: Vec<Value> = keys
        .into_iter()
        .map(|key| {
            let mut records = BTreeSet::from(["_".to_owned()]);
            for row in case.rows.iter().filter(|row| row.key == key) {
                let qid = row.item.strip_prefix(ENTITY).expect("a case item is an entity IRI");
                records.insert(format!("{qid},item,"));
                if let Some(label) = row.label {
                    records.insert(format!("{qid},label,{}", encode_for_uri(label)));
                }
                if let Some(cid) = row.cid {
                    records.insert(format!("{qid},P662,{}", encode_for_uri(cid)));
                }
            }
            json!({
                "key": {"type": "literal", "value": key},
                "recordCount": {"type": "literal", "value": records.len().to_string()},
                "records": {"type": "literal", "value": records.into_iter().collect::<Vec<_>>().join("|")},
            })
        })
        .collect();
    json!({
        "head": {"vars": ["key", "recordCount", "records"]},
        "results": {"bindings": bindings},
    })
}

fn chemical(key: &str, item: &Item) -> Chemical {
    Chemical {
        inchikey: inchikey(key),
        qid: item.qid.parse().expect("a case item is a QID"),
        label: item.label.map(str::to_owned),
        pubchem_cids: item
            .pubchem_cids
            .iter()
            .map(|cid| cid.parse().expect("an expected CID is valid"))
            .collect(),
    }
}

fn qid(text: &str) -> Qid {
    text.parse().expect("a case item is a QID")
}

fn answer(key: &str, expected: &table::Answer) -> Result<Answer, MalformedCid> {
    match expected {
        table::Answer::Matched(item) => Ok(Answer::Matched(chemical(key, item))),
        table::Answer::Ambiguous(items) => Ok(Answer::Ambiguous(
            items.iter().map(|item| chemical(key, item)).collect(),
        )),
        table::Answer::NotFound => Ok(Answer::NotFound),
        table::Answer::MalformedCid { qid: item, value } => Err(MalformedCid {
            qid: qid(item),
            source: PubchemCidError((*value).to_owned()),
        }),
    }
}

#[test]
fn every_case_gives_its_answer() {
    for case in CASES {
        let keys: Vec<InChIKey> = case.keys.iter().map(|key| inchikey(key)).collect();
        let parsed = Lookup::new(&keys).parse(&reply(case));
        match (&case.expected, parsed) {
            (Expected::Answers(expected), Ok(answers)) => {
                let expected: BTreeMap<InChIKey, Result<Answer, MalformedCid>> = expected
                    .iter()
                    .map(|(key, expected)| (inchikey(key), answer(key, expected)))
                    .collect();
                assert_eq!(answers, expected, "{}", case.name);
            }
            (Expected::LookupError, Err(ReplyError::Lookup(_)))
            | (Expected::ConflictingLabels, Err(ReplyError::ConflictingLabels { .. })) => {}
            (_, parsed) => panic!("{}: unexpected {parsed:?}", case.name),
        }
    }
}

#[test]
fn items_from_a_store_decide_as_the_reply_does() {
    for case in CASES {
        let Expected::Answers(expected) = case.expected else {
            continue;
        };
        for (key, expected) in expected {
            let items = match expected {
                table::Answer::Matched(item) => vec![chemical(key, item)],
                table::Answer::Ambiguous(items) => {
                    items.iter().rev().map(|item| chemical(key, item)).collect()
                }
                table::Answer::NotFound => Vec::new(),
                table::Answer::MalformedCid { .. } => continue,
            };
            assert_eq!(
                Ok(Answer::from_items(items)),
                answer(key, expected),
                "{}",
                case.name
            );
        }
    }
}

#[test]
fn items_from_a_store_give_their_answer() {
    for case in STORE_CASES {
        let items = case
            .items
            .iter()
            .map(|item| chemical(case.key, item))
            .collect();
        assert_eq!(
            Ok(Answer::from_items(items)),
            answer(case.key, &case.expected),
            "{}",
            case.name
        );
    }
}

#[test]
fn raw_items_from_a_store_give_their_answer() {
    for case in RAW_CASES {
        let items = case
            .items
            .iter()
            .map(|item| {
                let raw = RawChemical {
                    label: item.label.map(str::to_owned),
                    pubchem_cids: item
                        .pubchem_cids
                        .iter()
                        .map(|&cid| cid.to_owned())
                        .collect(),
                };
                (qid(item.qid), raw)
            })
            .collect();
        assert_eq!(
            Answer::from_raw_items(inchikey(case.key), items),
            answer(case.key, &case.expected),
            "{}",
            case.name
        );
    }
}

#[test]
fn raw_rows_decide_as_the_reply_does() {
    for case in CASES {
        let Expected::Answers(expected) = case.expected else {
            continue;
        };
        for (key, expected) in expected {
            let mut items: BTreeMap<Qid, RawChemical> = BTreeMap::new();
            for row in case.rows.iter().filter(|row| row.key == *key) {
                let item = items
                    .entry(Qid::from_entity_iri(row.item).expect("a case item is an entity IRI"))
                    .or_default();
                if let Some(label) = row.label {
                    item.label = Some(label.to_owned());
                }
                if let Some(cid) = row.cid {
                    item.pubchem_cids.insert(cid.to_owned());
                }
            }
            assert_eq!(
                Answer::from_raw_items(inchikey(key), items),
                answer(key, expected),
                "{}",
                case.name
            );
        }
    }
}

#[test]
fn pubchem_cids_order_by_number() {
    let cids: BTreeSet<PubchemCid> = CIDS_IN_ORDER
        .iter()
        .rev()
        .map(|cid| cid.parse().expect("a case CID is valid"))
        .collect();
    let texts: Vec<String> = cids.iter().map(ToString::to_string).collect();
    assert_eq!(texts, CIDS_IN_ORDER);
}

#[test]
fn pubchem_cids_are_positive_decimal_integers() {
    for &(text, number) in CIDS {
        assert_eq!(
            text.parse::<PubchemCid>().ok().map(PubchemCid::get),
            number,
            "{text:?}"
        );
    }
}

#[test]
fn the_query_is_the_one_wikidata_answered() {
    let keys = [
        "AAAAAAAAAAAAAA-UHFFFAOYSA-N",
        "RYYVLZVUVIJVGH-UHFFFAOYSA-N",
        "WQZGKKKJIJFFOK-UHFFFAOYSA-N",
    ]
    .map(inchikey);
    let lookup = Lookup::new(&keys);
    assert_eq!(lookup.query(), include_str!("../queries/three-keys.rq"));

    let reply: Value = serde_json::from_str(include_str!("../replies/wdqs-2026-12-12.json"))
        .expect("the recorded reply is JSON");
    let answers = lookup
        .parse(&reply)
        .expect("Wikidata's reply passes the check");
    let qid = |text: &str| text.parse::<Qid>().expect("a QID");
    let cids = |number: &str| BTreeSet::from([number.parse::<PubchemCid>().expect("a CID")]);
    assert_eq!(
        answers,
        BTreeMap::from([
            (keys[0], Ok(Answer::NotFound)),
            (
                keys[1],
                Ok(Answer::Matched(Chemical {
                    inchikey: keys[1],
                    qid: qid("Q60235"),
                    label: Some("caffeine".to_owned()),
                    pubchem_cids: cids("2519"),
                }))
            ),
            (
                keys[2],
                Ok(Answer::Ambiguous(vec![
                    Chemical {
                        inchikey: keys[2],
                        qid: qid("Q424248"),
                        label: Some("pyranose".to_owned()),
                        pubchem_cids: cids("206"),
                    },
                    Chemical {
                        inchikey: keys[2],
                        qid: qid("Q23905960"),
                        label: Some("glucopyranose".to_owned()),
                        pubchem_cids: cids("206"),
                    },
                ]))
            ),
        ])
    );
}
