//! Runs every row of the case table.

mod table;

use chemical_identity::{Answer, Chemical, InChIKey, PubchemCid};
use std::collections::BTreeSet;
use table::{CIDS, CIDS_IN_ORDER, Item, STORE_CASES};

fn inchikey(text: &str) -> InChIKey {
    text.parse().expect("a case key is a full InChIKey")
}

fn chemical(key: &str, item: &Item) -> Chemical {
    Chemical {
        inchikey: inchikey(key),
        qid: item.qid.parse().expect("a case item is a QID"),
        label: item.label.map(str::to_owned),
        pubchem_cids: item
            .pubchem_cids
            .iter()
            .map(|cid| cid.parse().expect("a case CID is valid"))
            .collect(),
    }
}

fn answer(key: &str, expected: &table::Answer) -> Answer {
    match expected {
        table::Answer::Matched(item) => Answer::Matched(chemical(key, item)),
        table::Answer::Ambiguous(items) => {
            Answer::Ambiguous(items.iter().map(|item| chemical(key, item)).collect())
        }
        table::Answer::NotFound => Answer::NotFound,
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
            Answer::from_items(items),
            answer(case.key, &case.expected),
            "{}",
            case.name
        );
    }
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
fn pubchem_cids_order_by_number() {
    let cids: BTreeSet<PubchemCid> = CIDS_IN_ORDER
        .iter()
        .rev()
        .map(|cid| cid.parse().expect("a case CID is valid"))
        .collect();
    let texts: Vec<String> = cids.iter().map(ToString::to_string).collect();
    assert_eq!(texts, CIDS_IN_ORDER);
}
