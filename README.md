# chemical-identity

[![CI](https://github.com/commons-research/chemical-identity/actions/workflows/rust.yml/badge.svg)](https://github.com/commons-research/chemical-identity/actions/workflows/rust.yml)
[![License: MIT OR Apache-2.0](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg)](#license)

`chemical-identity` decides which Wikidata items a full InChIKey denotes. It takes and returns plain data.

An item denotes a key when its `P235` statement is the key, written in full. Each key gets one [`Answer`].

- [`Answer::Matched`] when one item states the key.
- [`Answer::Ambiguous`] when several do, with every item kept and ordered by QID.
- [`Answer::NotFound`] when none does.

Each item is a [`Chemical`] with its [`Qid`], its English label when it has one, and its PubChem CIDs ([`PubchemCid`], `P662`) in numeric order.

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

Every answer of the crate is a row of the case table in [`tests/cases/table.rs`](tests/cases/table.rs).

## License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or [MIT license](LICENSE-MIT) at your option.
