// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use ultrastate_receipts::{sha256, Record, RocqRecord, RocqSource};

use crate::utils_tests::toy_rocq::{name_of, COUNTER_RECORD, ROCQ_RECORD};
use crate::utils_tests::ToyRocq;

#[test]
fn the_text_of_a_record() {
    let toy = ToyRocq::new();
    let claims: String = ToyRocq::claims()
        .iter()
        .map(|claim| format!("{claim}\n"))
        .collect();
    let file = |kind: &str, name: &str, path: &str| {
        format!("- {kind} `{name}`: `{}`\n", sha256(toy.checkout.read(path)))
    };
    let proof = |name: &str| file("Proof", name, &format!("examples/toy/rocq/{name}"));
    let sources = [
        file(
            "Configuration",
            "MCToy.cfg",
            "examples/toy/spec/config/MCToy.cfg",
        ),
        file("Module", "Lib.tla", "examples/toy/spec/lib/Lib.tla"),
        file("Module", "Toy.tla", "examples/toy/spec/Toy.tla"),
        proof("ToyInvariant.tla"),
        proof("out/Exec.v"),
        proof("out/Safety.v"),
        proof("out/Spec.v"),
        proof("out/Tactic.v"),
        proof("out/attempt1/A_Tick.v"),
        proof("out/attempt2/B_Tick.v"),
        proof("out/inv/A.v"),
        proof("out/inv/B.v"),
        proof("proof.txt"),
        file("Library", "Ranges.v", "rocq/lib/Ranges.v"),
        file("Library", "more/Majority.v", "rocq/lib/more/Majority.v"),
        "- Version `rocq`: `9.3.1`\n- Version `tla-rs`: `aaaa`\n".to_owned(),
        file("Axioms", "rocq-axioms.txt", "rocq-axioms.txt"),
        file(
            "Refused errors",
            "conformance/refused/rocq.txt",
            "conformance/refused/rocq.txt",
        ),
    ]
    .concat();
    let text = toy.checkout.read(ROCQ_RECORD);
    let start =
        "# Rocq proof record of `examples/toy`\n\nThe Rocq gate writes this file again after ";
    assert!(text.starts_with(start), "{text}");
    let summary = "\n## Claims\n\nproved: the theorem `safety`, 2 lemmas; the translation agrees with the TLA+ \
                   specification on 1203 cases.\n\nThe specification is written in TLA+, and ";
    assert!(text.contains(summary), "{text}");
    let end = format!("\n\n{claims}\n## Sources\n\n{sources}\nContent: ");
    assert!(text.contains(&end), "{text}");
    assert_eq!(Record::new(text).edited(), None);
}

#[test]
fn the_record_of_a_specification_written_in_rocq_says_so() {
    let toy = ToyRocq::new();
    let text = toy.checkout.read(COUNTER_RECORD);
    let says = "\n\nproved: the theorem `safety`, 1 lemma; the specification is the Rocq text, no TLA+ was \
                compared.\n\nThe specification is the Rocq text. No TLA+ specification was compared.\n\n";
    assert!(text.contains(says), "{text}");
    assert!(!text.contains("- Comparison "), "{text}");
    let record = RocqRecord::open(toy.counter()).unwrap();
    assert_eq!(record.source(), RocqSource::Rocq);
    assert!(record.proved());
    let error = record.pending(ToyRocq::comparison()).unwrap_err();
    assert_eq!(
        error.to_string(),
        "the specification is the Rocq text: there is no TLA+ to compare"
    );
}

#[test]
fn a_record_that_does_not_exist_holds_nothing_and_is_not_created() {
    let toy = ToyRocq::inputs();
    let mut record = toy.open();
    assert_eq!((record.known().len(), record.dropped().len()), (0, 0));
    assert_eq!(record.problem(), None);
    assert!(!record.proved());
    assert_eq!(
        record.summary(),
        "not proved: no theorem, 0 lemmas; no comparison with the TLA+ specification"
    );
    assert!(!record.drop_stale().unwrap());
    assert!(!record.proof().file().exists());
}

#[test]
fn a_current_record_is_left_as_it_is() {
    let toy = ToyRocq::new();
    let before = toy.checkout.read(ROCQ_RECORD);
    let mut record = toy.open();
    assert_eq!(record.known(), ToyRocq::claims());
    assert!(record.proved());
    assert!(!record.drop_stale().unwrap());
    assert_eq!(toy.checkout.read(ROCQ_RECORD), before);
}

#[test]
fn stale_claims_are_dropped_with_their_reasons() {
    let toy = ToyRocq::new();
    toy.checkout
        .append("examples/toy/rocq/out/inv/B.v", "changed\n");
    let mut record = toy.open();
    let dropped: Vec<String> = record
        .dropped()
        .iter()
        .map(|(claim, _)| name_of(claim))
        .collect();
    assert_eq!(dropped, ["B_Tick", "safety"]);
    for (_, reasons) in record.dropped() {
        assert_eq!(reasons.len(), 1);
        assert!(reasons[0].starts_with("Proof `out/inv/B.v` differs: "));
    }
    assert!(!record.proved());
    assert!(record.drop_stale().unwrap());
    assert!(!record.drop_stale().unwrap());
    let text = toy.checkout.read(ROCQ_RECORD);
    assert!(
        !text.contains("B_Tick") && !text.contains("inv/B.v"),
        "{text}"
    );
    assert_eq!(toy.known(), ["comparison", "A_Tick"]);
    assert_eq!(toy.open().dropped(), []);
}

#[test]
fn an_edited_record_counts_for_nothing() {
    let toy = ToyRocq::new();
    toy.checkout.edit(ROCQ_RECORD);
    let mut record = toy.open();
    assert!(record.problem().unwrap().starts_with("it was edited: "));
    assert_eq!((record.known().len(), record.dropped().len()), (0, 0));
    assert!(record.drop_stale().unwrap());
    let written = toy.open();
    assert_eq!((written.problem(), written.known().len()), (None, 0));
}

#[test]
fn a_changed_pin_of_tla_rs_is_written_again_without_a_comparison_to_drop() {
    let toy = ToyRocq::inputs();
    let mut record = toy.open();
    let pending = record.pending(ToyRocq::lemma_a()).unwrap();
    record.accept(pending).unwrap();
    toy.checkout.replace("Cargo.toml", "aaaa", "dddd");
    let mut again = toy.open();
    assert_eq!((again.known().len(), again.dropped().len()), (1, 0));
    assert!(again.drop_stale().unwrap());
    assert!(toy
        .checkout
        .read(ROCQ_RECORD)
        .contains("- Version `tla-rs`: `dddd`\n"));
}
