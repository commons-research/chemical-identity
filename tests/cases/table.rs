//! The case table of `chemical-identity` as data.
//!
//! Each case lists the requested keys, the solutions the Wikidata Query
//! Service finds for them, and the answer the block gives. A row is one
//! solution of the selection `?item wdt:P235 ?key` with the optional English
//! `rdfs:label` and `P662` value. The harness encodes the rows into the reply
//! shape of the query that `wikidata-lookup` builds. `absent` names requested
//! keys whose presence record the reply leaves out, which is how a truncated
//! reply looks.

/// One solution of the lookup: the key, the item IRI, its English label and
/// one PubChem CID.
pub struct Row {
    pub key: &'static str,
    pub item: &'static str,
    pub label: Option<&'static str>,
    pub cid: Option<&'static str>,
}

/// One item of an expected answer.
pub struct Item {
    pub qid: &'static str,
    pub label: Option<&'static str>,
    pub pubchem_cids: &'static [&'static str],
}

/// The expected outcome of a case.
pub enum Expected {
    /// One answer per requested key, in key order.
    Answers(&'static [(&'static str, Answer)]),
    /// The reply fails the strict check of `wikidata-lookup`, so none of its answers are used.
    LookupError,
    /// An item has two English labels, so none of the reply's answers are used.
    ConflictingLabels,
}

/// The expected answer for one key.
pub enum Answer {
    Matched(Item),
    Ambiguous(&'static [Item]),
    NotFound,
    /// An item of this key has a `P662` value that is no PubChem CID. The
    /// other keys of the reply keep their answers. The error names the lowest
    /// such QID and its lowest such value in text order.
    MalformedCid {
        qid: &'static str,
        value: &'static str,
    },
}

/// One item as a store holds it, with its `P662` values as written.
pub struct RawItem {
    pub qid: &'static str,
    pub label: Option<&'static str>,
    pub pubchem_cids: &'static [&'static str],
}

/// The raw items a store holds for one key, and the answer they give.
pub struct RawCase {
    pub name: &'static str,
    pub key: &'static str,
    pub items: &'static [RawItem],
    pub expected: Answer,
}

/// The items a store holds for one key, and the answer they give.
pub struct StoreCase {
    pub name: &'static str,
    pub key: &'static str,
    pub items: &'static [Item],
    pub expected: Answer,
}

pub struct Case {
    pub name: &'static str,
    pub keys: &'static [&'static str],
    pub rows: &'static [Row],
    pub absent: &'static [&'static str],
    pub expected: Expected,
}

pub const CIDS_IN_ORDER: &[&str] = &["9", "206", "999", "1000", "2519"];

const CAFFEINE: &str = "RYYVLZVUVIJVGH-UHFFFAOYSA-N";
const GLUCOSE: &str = "WQZGKKKJIJFFOK-UHFFFAOYSA-N";
const ALPHA: &str = "AOPJIQXDBLPZDD-UHFFFAOYSA-N";
const BETA: &str = "CSLHHTJTXNNRSR-UHFFFAOYSA-N";
const GAMMA: &str = "JBFOLLJCGUCDQP-UHFFFAOYSA-N";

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

const fn row(
    key: &'static str,
    item: &'static str,
    label: Option<&'static str>,
    cid: Option<&'static str>,
) -> Row {
    Row {
        key,
        item,
        label,
        cid,
    }
}

pub const CASES: &[Case] = &[
    Case {
        name: "one item is matched",
        keys: &[CAFFEINE],
        rows: &[row(
            CAFFEINE,
            "http://www.wikidata.org/entity/Q60235",
            Some("caffeine"),
            Some("2519"),
        )],
        absent: &[],
        expected: Expected::Answers(&[(
            CAFFEINE,
            Answer::Matched(Item {
                qid: "Q60235",
                label: Some("caffeine"),
                pubchem_cids: &["2519"],
            }),
        )]),
    },
    Case {
        name: "several items are ambiguous and every item is kept",
        keys: &[GLUCOSE],
        rows: &[
            row(
                GLUCOSE,
                "http://www.wikidata.org/entity/Q424248",
                Some("pyranose"),
                Some("206"),
            ),
            row(
                GLUCOSE,
                "http://www.wikidata.org/entity/Q23905960",
                Some("glucopyranose"),
                Some("206"),
            ),
        ],
        absent: &[],
        expected: Expected::Answers(&[(
            GLUCOSE,
            Answer::Ambiguous(&[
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
        )]),
    },
    Case {
        name: "a key with no item is not found",
        keys: &[ALPHA],
        rows: &[],
        absent: &[],
        expected: Expected::Answers(&[(ALPHA, Answer::NotFound)]),
    },
    Case {
        name: "two PubChem CIDs, one repeated, come back once each and sorted",
        keys: &[BETA],
        rows: &[
            row(
                BETA,
                "http://www.wikidata.org/entity/Q20",
                Some("compound beta"),
                Some("102"),
            ),
            row(
                BETA,
                "http://www.wikidata.org/entity/Q20",
                Some("compound beta"),
                Some("101"),
            ),
            row(
                BETA,
                "http://www.wikidata.org/entity/Q20",
                Some("compound beta"),
                Some("102"),
            ),
        ],
        absent: &[],
        expected: Expected::Answers(&[(
            BETA,
            Answer::Matched(Item {
                qid: "Q20",
                label: Some("compound beta"),
                pubchem_cids: &["101", "102"],
            }),
        )]),
    },
    Case {
        name: "PubChem CIDs sort as numbers",
        keys: &[BETA],
        rows: &[
            row(
                BETA,
                "http://www.wikidata.org/entity/Q20",
                Some("compound beta"),
                Some("1000"),
            ),
            row(
                BETA,
                "http://www.wikidata.org/entity/Q20",
                Some("compound beta"),
                Some("999"),
            ),
        ],
        absent: &[],
        expected: Expected::Answers(&[(
            BETA,
            Answer::Matched(Item {
                qid: "Q20",
                label: Some("compound beta"),
                pubchem_cids: &["999", "1000"],
            }),
        )]),
    },
    Case {
        name: "a malformed PubChem CID refuses its key and leaves the other keys answered",
        keys: &[CAFFEINE, BETA],
        rows: &[
            row(
                CAFFEINE,
                "http://www.wikidata.org/entity/Q60235",
                Some("caffeine"),
                Some("2519"),
            ),
            row(
                BETA,
                "http://www.wikidata.org/entity/Q20",
                Some("compound beta"),
                Some("101"),
            ),
            row(
                BETA,
                "http://www.wikidata.org/entity/Q20",
                Some("compound beta"),
                Some("10a"),
            ),
        ],
        absent: &[],
        expected: Expected::Answers(&[
            (
                BETA,
                Answer::MalformedCid {
                    qid: "Q20",
                    value: "10a",
                },
            ),
            (
                CAFFEINE,
                Answer::Matched(Item {
                    qid: "Q60235",
                    label: Some("caffeine"),
                    pubchem_cids: &["2519"],
                }),
            ),
        ]),
    },
    Case {
        name: "a zero PubChem CID is malformed",
        keys: &[BETA],
        rows: &[row(
            BETA,
            "http://www.wikidata.org/entity/Q20",
            Some("compound beta"),
            Some("0"),
        )],
        absent: &[],
        expected: Expected::Answers(&[(
            BETA,
            Answer::MalformedCid {
                qid: "Q20",
                value: "0",
            },
        )]),
    },
    Case {
        name: "malformed PubChem CIDs on two items name the lowest QID and its lowest value",
        keys: &[GAMMA],
        rows: &[
            row(
                GAMMA,
                "http://www.wikidata.org/entity/Q31",
                None,
                Some("7a"),
            ),
            row(
                GAMMA,
                "http://www.wikidata.org/entity/Q30",
                None,
                Some("101"),
            ),
            row(
                GAMMA,
                "http://www.wikidata.org/entity/Q30",
                None,
                Some("abc"),
            ),
            row(GAMMA, "http://www.wikidata.org/entity/Q30", None, Some("0")),
        ],
        absent: &[],
        expected: Expected::Answers(&[(
            GAMMA,
            Answer::MalformedCid {
                qid: "Q30",
                value: "0",
            },
        )]),
    },
    Case {
        name: "a label with a comma and quotation marks keeps them",
        keys: &[ALPHA],
        rows: &[row(
            ALPHA,
            "http://www.wikidata.org/entity/Q10",
            Some("alpha, \"compound\""),
            Some("101"),
        )],
        absent: &[],
        expected: Expected::Answers(&[(
            ALPHA,
            Answer::Matched(Item {
                qid: "Q10",
                label: Some("alpha, \"compound\""),
                pubchem_cids: &["101"],
            }),
        )]),
    },
    Case {
        name: "an item without an English label is matched without a label",
        keys: &[GAMMA],
        rows: &[row(
            GAMMA,
            "http://www.wikidata.org/entity/Q31",
            None,
            Some("303"),
        )],
        absent: &[],
        expected: Expected::Answers(&[(
            GAMMA,
            Answer::Matched(Item {
                qid: "Q31",
                label: None,
                pubchem_cids: &["303"],
            }),
        )]),
    },
    Case {
        name: "matched, ambiguous and not found answers in one reply",
        keys: &[ALPHA, BETA, GAMMA],
        rows: &[
            row(
                BETA,
                "http://www.wikidata.org/entity/Q20",
                Some("compound beta"),
                Some("101"),
            ),
            row(
                BETA,
                "http://www.wikidata.org/entity/Q20",
                Some("compound beta"),
                Some("102"),
            ),
            row(
                GAMMA,
                "http://www.wikidata.org/entity/Q30",
                Some("compound gamma"),
                None,
            ),
            row(
                GAMMA,
                "http://www.wikidata.org/entity/Q31",
                None,
                Some("303"),
            ),
        ],
        absent: &[],
        expected: Expected::Answers(&[
            (ALPHA, Answer::NotFound),
            (
                BETA,
                Answer::Matched(Item {
                    qid: "Q20",
                    label: Some("compound beta"),
                    pubchem_cids: &["101", "102"],
                }),
            ),
            (
                GAMMA,
                Answer::Ambiguous(&[
                    Item {
                        qid: "Q30",
                        label: Some("compound gamma"),
                        pubchem_cids: &[],
                    },
                    Item {
                        qid: "Q31",
                        label: None,
                        pubchem_cids: &["303"],
                    },
                ]),
            ),
        ]),
    },
    Case {
        name: "two different English labels for one item are an error",
        keys: &[BETA],
        rows: &[
            row(
                BETA,
                "http://www.wikidata.org/entity/Q20",
                Some("compound beta"),
                None,
            ),
            row(
                BETA,
                "http://www.wikidata.org/entity/Q20",
                Some("beta compound"),
                None,
            ),
        ],
        absent: &[],
        expected: Expected::ConflictingLabels,
    },
    Case {
        name: "a reply missing a requested key is an error",
        keys: &[ALPHA, CAFFEINE],
        rows: &[row(
            CAFFEINE,
            "http://www.wikidata.org/entity/Q60235",
            Some("caffeine"),
            Some("2519"),
        )],
        absent: &[ALPHA],
        expected: Expected::LookupError,
    },
    Case {
        name: "a reply with an unrequested key is an error",
        keys: &[CAFFEINE],
        rows: &[
            row(
                CAFFEINE,
                "http://www.wikidata.org/entity/Q60235",
                Some("caffeine"),
                Some("2519"),
            ),
            row(
                GLUCOSE,
                "http://www.wikidata.org/entity/Q424248",
                Some("pyranose"),
                Some("206"),
            ),
        ],
        absent: &[],
        expected: Expected::LookupError,
    },
    Case {
        name: "a reply item with a leading zero is an error",
        keys: &[CAFFEINE],
        rows: &[row(
            CAFFEINE,
            "http://www.wikidata.org/entity/Q0042",
            None,
            None,
        )],
        absent: &[],
        expected: Expected::LookupError,
    },
];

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

pub const RAW_CASES: &[RawCase] = &[
    RawCase {
        name: "no raw item is not found",
        key: ALPHA,
        items: &[],
        expected: Answer::NotFound,
    },
    RawCase {
        name: "one raw item without a label is matched without a label",
        key: GAMMA,
        items: &[RawItem {
            qid: "Q31",
            label: None,
            pubchem_cids: &["303"],
        }],
        expected: Answer::Matched(Item {
            qid: "Q31",
            label: None,
            pubchem_cids: &["303"],
        }),
    },
    RawCase {
        name: "raw items order by QID number and their CIDs by number",
        key: ALPHA,
        items: &[
            RawItem {
                qid: "Q10",
                label: Some("alpha"),
                pubchem_cids: &["1000", "999"],
            },
            RawItem {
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
                label: Some("alpha"),
                pubchem_cids: &["999", "1000"],
            },
        ]),
    },
    RawCase {
        name: "a malformed raw CID refuses the key, naming the lowest QID and its lowest value",
        key: GAMMA,
        items: &[
            RawItem {
                qid: "Q31",
                label: None,
                pubchem_cids: &["7a"],
            },
            RawItem {
                qid: "Q30",
                label: Some("compound gamma"),
                pubchem_cids: &["101", "abc", "0"],
            },
        ],
        expected: Answer::MalformedCid {
            qid: "Q30",
            value: "0",
        },
    },
];
