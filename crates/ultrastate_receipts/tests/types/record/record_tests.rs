// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use ultrastate_receipts::{sha256, Kind, ReceiptError, Record};

#[test]
fn a_sealed_text_is_not_edited() {
    let text = Record::seal("# α\n\n").unwrap();
    assert_eq!(text, format!("# α\n\nContent: {}\n", sha256("# α\n\n")));
    assert_eq!(Record::new(text.clone()).edited(), None);
    assert_eq!(Record::new(text.clone()).text(), text);
    let refused = Record::seal("no line break").unwrap_err();
    assert_eq!(
        refused,
        ReceiptError::invalid("the text of a receipt ends in a line break")
    );
}

#[test]
fn every_edit_of_a_sealed_text_is_seen() {
    let text = Record::seal("# a\n\nbody\n\n").unwrap();
    let last = "its last line holds no SHA-256 of its text";
    let other = "its text does not have the SHA-256 its last line holds";
    let final_line = text.lines().last().unwrap();
    let edits = [
        (text.replace("body", "bodY"), other),
        (format!("x{text}"), other),
        (format!("{text}\n"), last),
        (text[..text.len() - 1].to_owned(), last),
        (String::new(), last),
        (text.replace("Content: ", " Content: "), last),
        (format!("{text}{final_line}\n"), other),
        (text.replace("Content: ", "Content:_"), last),
        (format!("{}A\n", &text[..text.len() - 2]), last),
    ];
    for (edit, reason) in edits {
        assert_eq!(Record::new(edit.clone()).edited(), Some(reason), "{edit:?}");
    }
}

#[test]
fn a_record_of_its_last_line_alone() {
    let text = format!("Content: {}\n", sha256(""));
    assert_eq!(Record::new(text).edited(), None);
}

#[test]
fn a_difference_names_both_values() {
    let text = [("A.tla", 'a'), ("B.tla", 'b'), ("C.tla", 'c')]
        .iter()
        .map(|(name, value)| format!("- Module `{name}`: `{}`", value.to_string().repeat(64)))
        .collect::<Vec<_>>()
        .join("\n");
    let now = |_: Kind, name: &str| match name {
        "A.tla" => Some("a".repeat(64)),
        "B.tla" => Some("d".repeat(64)),
        _ => None,
    };
    assert_eq!(
        Record::new(text).differences(now),
        [
            format!(
                "Module `B.tla` differs: the receipt names {}, the checkout has {}",
                "b".repeat(12),
                "d".repeat(12)
            ),
            "Module `C.tla` is not in the checkout".to_owned(),
        ]
    );
}

#[test]
fn a_difference_shortens_by_characters() {
    let text = "- Version `v`: `ααααααααααααααα`";
    let found = Record::new(text).differences(|_, _| Some("β".to_owned()));
    assert_eq!(
        found,
        ["Version `v` differs: the receipt names αααααααααααα, the checkout has β"]
    );
}

#[test]
fn a_committed_record_of_each_kind_is_sealed_and_names_its_sources() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let kinds = |list: &[Kind]| list.to_vec();
    let records = [
        (
            "examples/paxos/paxos_single/out/paxos_single.receipt.md",
            kinds(&[
                Kind::Configuration,
                Kind::Module,
                Kind::Core,
                Kind::Version,
                Kind::RefusedErrors,
            ]),
        ),
        (
            "examples/raft/raft_reads/out/raft_reads_terms.exploration.md",
            kinds(&[
                Kind::Configuration,
                Kind::Module,
                Kind::Core,
                Kind::Version,
                Kind::RefusedErrors,
            ]),
        ),
        (
            "examples/paxos/paxos_single/proof/proof.receipt.md",
            kinds(&[
                Kind::Proof,
                Kind::Module,
                Kind::Version,
                Kind::RefusedErrors,
            ]),
        ),
    ];
    for (path, wanted) in records {
        let record = Record::read(&root.join(path)).unwrap().unwrap();
        assert_eq!(record.edited(), None, "{path}");
        let mut found: Vec<Kind> = record
            .named()
            .iter()
            .map(ultrastate_receipts::NamedLine::kind)
            .collect();
        found.dedup();
        assert_eq!(found, wanted, "{path}");
    }
}
