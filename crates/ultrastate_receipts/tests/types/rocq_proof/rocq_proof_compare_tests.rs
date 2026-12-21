// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use ultrastate_receipts::{ReceiptError, Record, RocqProof, Status};

use crate::utils_tests::toy_rocq::{compare, COUNTER_RECORD, ROCQ_RECORD};
use crate::utils_tests::ToyRocq;

/// Asserts that the record is stale, that its problems start as `wanted`, and that exactly the
/// claims `known` still are.
fn assert_stale(toy: &ToyRocq, wanted: &[&str], known: &[&str]) {
    let (status, problems) = toy.compare();
    assert_eq!(status, Status::Stale);
    assert_eq!(problems.len(), wanted.len() + 1, "{problems:?}");
    for (problem, start) in problems.iter().zip(wanted) {
        assert!(problem.starts_with(start), "{problem}");
    }
    let count = format!("{} of its 4 claims are still known", known.len());
    assert_eq!(problems.last(), Some(&count));
    assert_eq!(toy.known(), known);
}

const ALL: [&str; 4] = ["comparison", "A_Tick", "B_Tick", "safety"];

#[test]
fn a_current_record_and_none() {
    let toy = ToyRocq::new();
    assert_eq!(toy.compare(), (Status::Current, Vec::new()));
    assert_eq!(compare(&toy.counter()), (Status::Current, Vec::new()));
    toy.checkout.remove(ROCQ_RECORD);
    assert_eq!(toy.compare(), (Status::Unchecked, Vec::new()));
    let root = toy.checkout.root();
    let none = RocqProof::new(root.join("examples/plain"), root, None);
    assert_eq!(compare(&none), (Status::NoProof, Vec::new()));
    assert!(none
        .summary()
        .unwrap_err()
        .to_string()
        .starts_with("no record "));
}

#[test]
fn a_changed_file_concerns_the_claims_that_rest_on_it() {
    let rocq = "examples/toy/rocq";
    let cases: [(&str, &str, &[&str]); 11] = [
        (
            "examples/toy/spec/Toy.tla",
            "Module `Toy.tla` differs: ",
            &["A_Tick", "B_Tick", "safety"],
        ),
        (
            "examples/toy/spec/lib/Lib.tla",
            "Module `Lib.tla` ",
            &["A_Tick", "B_Tick", "safety"],
        ),
        (
            "examples/toy/spec/config/MCToy.cfg",
            "Configuration `MCToy.cfg` ",
            &["A_Tick", "B_Tick", "safety"],
        ),
        (
            "ToyInvariant.tla",
            "Proof `ToyInvariant.tla` ",
            &["A_Tick", "B_Tick", "safety"],
        ),
        (
            "proof.txt",
            "Proof `proof.txt` ",
            &["A_Tick", "B_Tick", "safety"],
        ),
        (
            "out/Exec.v",
            "Proof `out/Exec.v` ",
            &["A_Tick", "B_Tick", "safety"],
        ),
        ("out/Spec.v", "Proof `out/Spec.v` ", &[]),
        ("out/Tactic.v", "Proof `out/Tactic.v` ", &["comparison"]),
        (
            "out/inv/B.v",
            "Proof `out/inv/B.v` ",
            &["comparison", "A_Tick"],
        ),
        (
            "out/attempt1/A_Tick.v",
            "Proof `out/attempt1/A_Tick.v` ",
            &["comparison", "B_Tick"],
        ),
        (
            "out/Safety.v",
            "Proof `out/Safety.v` ",
            &["comparison", "A_Tick", "B_Tick"],
        ),
    ];
    let toy = ToyRocq::new();
    for (path, problem, known) in cases {
        let path = if path.starts_with("examples") {
            path.to_owned()
        } else {
            format!("{rocq}/{path}")
        };
        let before = toy.checkout.read(&path);
        toy.checkout.append(&path, "changed\n");
        assert_stale(&toy, &[problem], known);
        toy.checkout.remove(&path);
        let (status, problems) = toy.compare();
        assert_eq!(status, Status::Stale);
        assert!(
            problems[0].ends_with(" is not in the checkout"),
            "{problems:?}"
        );
        let _file = toy.checkout.put(&path, &before);
        assert_eq!(toy.compare().0, Status::Current);
    }
}

#[test]
fn the_library_counts_for_every_claim() {
    let toy = ToyRocq::new();
    toy.checkout.append("rocq/lib/more/Majority.v", "changed\n");
    assert_stale(&toy, &["Library `more/Majority.v` differs: "], &[]);
    toy.checkout.remove("rocq/lib/more/Majority.v");
    assert_stale(
        &toy,
        &["Library `more/Majority.v` is not in the checkout"],
        &[],
    );
    let _file = toy
        .checkout
        .put("rocq/lib/more/Majority.v", "(* majorities *)\n");
    assert_eq!(toy.compare().0, Status::Current);
    let _new = toy.checkout.put("rocq/lib/more/New.v", "(* new *)\n");
    assert_stale(
        &toy,
        &["Library `more/New.v` is not named in the record"],
        &[],
    );
    toy.checkout.remove("rocq/lib/more/New.v");
    toy.checkout.append("rocq/lib/README.md", "changed\n");
    assert_eq!(toy.compare().0, Status::Current);
}

#[test]
fn the_versions_and_the_lists() {
    let toy = ToyRocq::new();
    for (path, new, problem, known) in [
        (
            "rocq-version",
            "9.3.2\n",
            "Version `rocq` differs: the receipt names 9.3.1, the checkout has 9.3.2",
            &[][..],
        ),
        (
            "rocq-axioms.txt",
            "functional_extensionality\n",
            "Axioms `rocq-axioms.txt` differs: ",
            &[],
        ),
        (
            "conformance/refused/rocq.txt",
            "case\toutcome\nmore\tx\n",
            "Refused errors `conformance/refused/rocq.txt` ",
            &[],
        ),
        (
            "Cargo.toml",
            "tla-tools-core = { git = \"g\", rev = \"dddd\" }\n",
            "Version `tla-rs` differs: ",
            &ALL[1..],
        ),
    ] {
        let before = toy.checkout.read(path);
        let _file = toy.checkout.put(path, new);
        assert_stale(&toy, &[problem], known);
        let _back = toy.checkout.put(path, &before);
    }
    toy.checkout
        .append("conformance/refused/proofs.txt", "more\terror\n");
    assert_eq!(toy.compare().0, Status::Current);
}

#[test]
fn what_the_checkout_lacks_is_the_one_reason() {
    for (path, why) in [
        ("rocq-version", "rocq-version: "),
        (
            "rocq-axioms.txt",
            "the checkout has no Axioms `rocq-axioms.txt`",
        ),
        (
            "conformance/refused/rocq.txt",
            "the checkout has no Refused errors `conformance/refused/rocq.txt`",
        ),
        ("Cargo.toml", "Cargo.toml pins 0 commits of tla-rs"),
        ("examples/toy/config.path", ""),
    ] {
        let toy = ToyRocq::new();
        toy.checkout.remove(path);
        let (status, problems) = toy.compare();
        assert_eq!((status, problems.len()), (Status::Stale, 1), "{path}");
        assert!(problems[0].contains(why), "{problems:?}");
    }
}

#[test]
fn a_specification_written_in_rocq_needs_neither_tla_rs_nor_config_path() {
    let toy = ToyRocq::new();
    toy.checkout.remove("Cargo.toml");
    assert_eq!(compare(&toy.counter()).0, Status::Current);
    let text = toy.checkout.read(COUNTER_RECORD);
    assert!(!text.contains("tla-rs"), "{text}");
    toy.checkout
        .append("examples/counter/rocq/proof.txt", "property More\n");
    let (status, problems) = compare(&toy.counter());
    assert_eq!(status, Status::Stale);
    assert!(problems[0].starts_with("Proof `proof.txt` differs: "));
    assert_eq!(problems[1..], ["1 of its 2 claims are still known"]);
}

#[test]
fn a_record_without_its_comparison_is_not_current() {
    let toy = ToyRocq::new();
    let line = format!("{}\n", ToyRocq::comparison());
    toy.checkout.seal(ROCQ_RECORD, &line, "");
    let (status, problems) = toy.compare();
    assert_eq!(status, Status::Stale);
    assert!(problems.contains(&"it holds no comparison with the TLA+ specification".to_owned()));
    // The rule holds when nothing else differs.
    let other = ToyRocq::inputs();
    let mut record = other.open();
    let pending = record.pending(ToyRocq::lemma_a()).unwrap();
    record.accept(pending).unwrap();
    assert_eq!(
        other.compare().1,
        [
            "it holds no comparison with the TLA+ specification",
            "1 of its 1 claims are still known"
        ]
    );
}

#[test]
fn a_change_of_the_source() {
    let toy = ToyRocq::new();
    toy.checkout
        .replace("examples/counter/rocq/proof.txt", "source rocq\n", "");
    let _paths = toy.checkout.put(
        "examples/counter/config.path",
        &toy.checkout.read("examples/toy/config.path"),
    );
    let (status, problems) = compare(&toy.counter());
    assert_eq!(status, Status::Stale);
    assert!(
        problems.contains(&"it holds no comparison with the TLA+ specification".to_owned()),
        "{problems:?}"
    );
    toy.checkout.remove("examples/toy/rocq/ToyInvariant.tla");
    std::fs::remove_dir_all(toy.checkout.root().join("examples/toy/spec")).unwrap();
    toy.checkout
        .append("examples/toy/rocq/proof.txt", "source rocq\n");
    let (other, held) = toy.compare();
    assert_eq!(other, Status::Stale);
    let why = "it holds a comparison, but the specification is the Rocq text: there is no TLA+ to compare";
    assert!(held.contains(&why.to_owned()), "{held:?}");
    assert_eq!(toy.known(), ["A_Tick", "B_Tick"]);
}

#[test]
fn an_edited_record_and_one_that_cannot_be_read() {
    let toy = ToyRocq::new();
    let text = toy.checkout.read(ROCQ_RECORD);
    let restore = || drop(toy.checkout.put(ROCQ_RECORD, &text));
    toy.checkout
        .replace(ROCQ_RECORD, "1200 `Step`", "9200 `Step`");
    toy.checkout.append("rocq/lib/Ranges.v", "changed\n");
    let (status, problems) = toy.compare();
    assert_eq!((status, problems.len()), (Status::Edited, 1));
    assert!(problems[0].starts_with("rocq.receipt.md was edited: "));
    restore();
    let lemma = ToyRocq::lemma_a().to_string();
    let version = "- Version `rocq`: `9.3.1`\n";
    for (old, new, why) in [
        (
            lemma.clone(),
            "- Lemma `A_Tick`".to_owned(),
            "no claim is written `- Lemma `A_Tick``",
        ),
        (
            lemma.clone(),
            format!("{lemma}\n{lemma}"),
            "it holds two claims of one name: ",
        ),
        (
            version.to_owned(),
            version.repeat(2),
            "it names Version `rocq` twice",
        ),
    ] {
        toy.checkout.seal(ROCQ_RECORD, &old, &new);
        let (found, why_not) = toy.compare();
        assert_eq!((found, why_not.len()), (Status::Stale, 1));
        assert!(why_not[0].starts_with(why), "{why_not:?}");
        restore();
    }
}

#[test]
fn a_thing_no_claim_rests_on_and_one_that_is_not_named() {
    let toy = ToyRocq::new();
    let text = toy.checkout.read(ROCQ_RECORD);
    let version = "- Version `rocq`: `9.3.1`\n";
    toy.checkout
        .seal(ROCQ_RECORD, version, &format!("{version}- Core `c`: `1`\n"));
    let (status, problems) = toy.compare();
    assert_eq!(status, Status::Stale);
    assert_eq!(problems[0], "it names Core `c`, on which no claim rests");
    assert_eq!(problems[1], "4 of its 4 claims are still known");
    let _whole = toy.checkout.put(ROCQ_RECORD, &text);
    let named = Record::new(text)
        .named()
        .iter()
        .find(|line| line.name() == "out/inv/B.v")
        .unwrap()
        .to_string();
    toy.checkout.seal(ROCQ_RECORD, &format!("{named}\n"), "");
    assert_stale(
        &toy,
        &["Proof `out/inv/B.v` is not named in the record"],
        &["comparison", "A_Tick"],
    );
}

#[test]
fn a_module_that_hides_the_one_compared() {
    let toy = ToyRocq::new();
    let _file = toy
        .checkout
        .put("examples/toy/rocq/Toy.tla", "---- MODULE Toy ----\n====\n");
    assert_stale(
        &toy,
        &["Module `Toy.tla` differs: "],
        &["A_Tick", "B_Tick", "safety"],
    );
}

#[test]
fn a_file_that_cannot_be_read_stops_the_comparison() {
    use std::os::unix::fs::PermissionsExt;
    let toy = ToyRocq::new();
    let file = toy.checkout.root().join("examples/toy/rocq/out/Spec.v");
    std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o000)).unwrap();
    let found = toy.proof().compare();
    std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o644)).unwrap();
    assert!(matches!(found, Err(ReceiptError::Io { .. })), "{found:?}");
}
