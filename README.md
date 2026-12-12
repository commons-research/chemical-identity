# chemical-identity

[![CI](https://github.com/commons-research/chemical-identity/actions/workflows/rust.yml/badge.svg)](https://github.com/commons-research/chemical-identity/actions/workflows/rust.yml)
[![License: MIT OR Apache-2.0](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg)](#license)

`chemical-identity` decides which Wikidata items a full InChIKey denotes. It takes and returns plain data. Your program sends the query with its own client, timeouts and retries.

An item denotes a key when its `P235` statement is the key, written in full. Each key gets one [`Answer`].

- [`Answer::Matched`] when one item states the key.
- [`Answer::Ambiguous`] when several do, with every item kept and ordered by QID.
- [`Answer::NotFound`] when none does.

Each item is a [`Chemical`] with its [`Qid`], its English label when it has one, and its PubChem CIDs ([`PubchemCid`], `P662`) in numeric order.

```rust
use chemical_identity::{Answer, InChIKey, Lookup};

let caffeine: InChIKey = "RYYVLZVUVIJVGH-UHFFFAOYSA-N".parse()?;
let lookup = Lookup::new([&caffeine]);

// The program posts lookup.query() to Wikidata and passes the decoded JSON reply.
let reply = serde_json::json!({
    "head": {"vars": ["key", "recordCount", "records"]},
    "results": {"bindings": [{
        "key": {"type": "literal", "value": "RYYVLZVUVIJVGH-UHFFFAOYSA-N"},
        "recordCount": {"type": "literal", "value": "4"},
        "records": {"type": "literal", "value": "_|Q60235,P662,2519|Q60235,item,|Q60235,label,caffeine"}
    }]}
});
let answers = lookup.parse(&reply)?;

let Ok(Answer::Matched(chemical)) = &answers[&caffeine] else {
    panic!("caffeine has one item");
};
assert_eq!(chemical.qid.to_string(), "Q60235");
assert_eq!(chemical.label.as_deref(), Some("caffeine"));
assert_eq!(chemical.pubchem_cids.iter().map(|cid| cid.get()).collect::<Vec<_>>(), [2519]);
# Ok::<(), Box<dyn std::error::Error>>(())
```

A program that keeps the items of each key in its own copy of Wikidata decides with [`Answer::from_raw_items`], which checks the `P662` values as written, or with [`Answer::from_items`] when the CIDs are already checked. The copy and a live lookup then give the same answers.

```rust
use chemical_identity::{Answer, Chemical, InChIKey};
use std::collections::BTreeSet;

let glucose: InChIKey = "WQZGKKKJIJFFOK-UHFFFAOYSA-N".parse()?;
let item = |qid: &str, label: &str| -> Result<Chemical, Box<dyn std::error::Error>> {
    Ok(Chemical {
        inchikey: glucose,
        qid: qid.parse()?,
        label: Some(label.to_owned()),
        pubchem_cids: BTreeSet::from(["206".parse()?]),
    })
};

let answer = Answer::from_items(vec![item("Q23905960", "glucopyranose")?, item("Q424248", "pyranose")?]);
let Answer::Ambiguous(items) = answer else {
    panic!("two items state the key");
};
assert_eq!(items.iter().map(|item| item.qid.to_string()).collect::<Vec<_>>(), ["Q424248", "Q23905960"]);
# Ok::<(), Box<dyn std::error::Error>>(())
```

## The reply check

Replies pass the strict check of [`wikidata-lookup`](https://github.com/commons-research/wikidata-lookup). A reply that lacks a requested key, answers an unrequested one or names an item with an invalid QID is a [`ReplyError`], and so is an item with two English labels. None of the answers of such a reply are used.

A `P662` value that is not a positive integer refuses only its key, which gets a [`MalformedCid`] in place of its answer.

Every answer of the crate is a row of the case table in [`tests/cases/table.rs`](tests/cases/table.rs).

## License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or [MIT license](LICENSE-MIT) at your option.
