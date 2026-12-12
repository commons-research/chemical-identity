//! The case table of `chemical-identity` as data.

/// One item of a case.
pub struct Item {
    pub qid: &'static str,
    pub label: Option<&'static str>,
    pub pubchem_cids: &'static [&'static str],
}

/// The expected answer for one key.
pub enum Answer {
    Matched(Item),
    Ambiguous(&'static [Item]),
    NotFound,
}

/// The items a store holds for one key, and the answer they give.
pub struct StoreCase {
    pub name: &'static str,
    pub key: &'static str,
    pub items: &'static [Item],
    pub expected: Answer,
}

pub const CIDS: &[(&str, Option<u64>)] = &[
    ("2519", Some(2519)),
    ("18446744073709551615", Some(u64::MAX)),
    ("0", None),
    ("0101", None),
    ("+5", None),
    ("10a", None),
    ("", None),
    ("18446744073709551616", None),
];

pub const CIDS_IN_ORDER: &[&str] = &["9", "206", "999", "1000", "2519"];

const CAFFEINE: &str = "RYYVLZVUVIJVGH-UHFFFAOYSA-N";
const GLUCOSE: &str = "WQZGKKKJIJFFOK-UHFFFAOYSA-N";
const ALPHA: &str = "AOPJIQXDBLPZDD-UHFFFAOYSA-N";

pub const STORE_CASES: &[StoreCase] = &[
    StoreCase {
        name: "no item is not found",
        key: ALPHA,
        items: &[],
        expected: Answer::NotFound,
    },
    StoreCase {
        name: "one item is matched",
        key: CAFFEINE,
        items: &[Item {
            qid: "Q60235",
            label: Some("caffeine"),
            pubchem_cids: &["2519"],
        }],
        expected: Answer::Matched(Item {
            qid: "Q60235",
            label: Some("caffeine"),
            pubchem_cids: &["2519"],
        }),
    },
    StoreCase {
        name: "several items are ambiguous, kept and ordered by QID",
        key: GLUCOSE,
        items: &[
            Item {
                qid: "Q23905960",
                label: Some("glucopyranose"),
                pubchem_cids: &["206"],
            },
            Item {
                qid: "Q424248",
                label: Some("pyranose"),
                pubchem_cids: &["206"],
            },
        ],
        expected: Answer::Ambiguous(&[
            Item {
                qid: "Q424248",
                label: Some("pyranose"),
                pubchem_cids: &["206"],
            },
            Item {
                qid: "Q23905960",
                label: Some("glucopyranose"),
                pubchem_cids: &["206"],
            },
        ]),
    },
    StoreCase {
        name: "QIDs order by number",
        key: ALPHA,
        items: &[
            Item {
                qid: "Q10",
                label: None,
                pubchem_cids: &[],
            },
            Item {
                qid: "Q9",
                label: None,
                pubchem_cids: &[],
            },
        ],
        expected: Answer::Ambiguous(&[
            Item {
                qid: "Q9",
                label: None,
                pubchem_cids: &[],
            },
            Item {
                qid: "Q10",
                label: None,
                pubchem_cids: &[],
            },
        ]),
    },
];
