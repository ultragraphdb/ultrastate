// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use ultrastate_receipts::{Kind, RocqClaim, RocqSource, RocqSubject};

use crate::utils_tests::ToyRocq;

fn key(kind: Kind, name: &str) -> (Kind, String) {
    (kind, name.to_owned())
}

#[test]
fn each_kind_of_claim_as_a_line() {
    let lines: Vec<String> = ToyRocq::claims().iter().map(ToString::to_string).collect();
    assert_eq!(
        lines,
        [
            "- Comparison of 3 `InitNode`, 1200 `Step`: Configuration `MCToy.cfg`; Module `Lib.tla`, `Toy.tla`; \
             Proof `ToyInvariant.tla`, `out/Exec.v`, `out/Spec.v`, `proof.txt`",
            "- Lemma `A_Tick` by `out/attempt1/A_Tick.v`: Proof `out/Spec.v`, `out/Tactic.v`, `out/inv/A.v`",
            "- Lemma `B_Tick` by `out/attempt2/B_Tick.v`: Proof `out/Spec.v`, `out/Tactic.v`, `out/inv/A.v`, \
             `out/inv/B.v`",
            "- Theorem `safety` by `out/Safety.v`: Proof `out/Spec.v`, `out/Tactic.v`, \
             `out/attempt1/A_Tick.v`, `out/attempt2/B_Tick.v`, `out/inv/A.v`, `out/inv/B.v`",
        ]
    );
    let alone = RocqClaim::lemma("L", "hand/L.v", []).unwrap();
    assert_eq!(alone.to_string(), "- Lemma `L` by `hand/L.v`");
}

#[test]
fn a_claim_rests_on_the_file_that_proved_it_and_a_comparison_on_the_translation() {
    let lemma = RocqClaim::lemma("L", "hand/L.v", []).unwrap();
    assert!(lemma.rests_on().contains(&key(Kind::Proof, "hand/L.v")));
    let cases = vec![("Step".to_owned(), 1)];
    let comparison = RocqClaim::comparison(cases.clone(), []).unwrap();
    let files: Vec<&str> = comparison
        .rests_on()
        .iter()
        .map(|(_, name)| name.as_str())
        .collect();
    assert_eq!(files, RocqClaim::COMPARED);
    assert_eq!(comparison.subject(), &RocqSubject::Comparison(cases));
}

#[test]
fn what_no_record_can_name_is_refused() {
    let refused = |claim: Result<RocqClaim, _>| match claim {
        Err(error) => ultrastate_receipts::ReceiptError::to_string(&error),
        Ok(claim) => panic!("{claim}"),
    };
    let lemma = |name: &str, file: &str| refused(RocqClaim::lemma(name, file, []));
    assert_eq!(lemma("", "L.v"), "a record cannot name ``");
    assert_eq!(lemma("a`b", "L.v"), "a record cannot name `a`b`");
    assert_eq!(lemma("L", "a\nb.v"), "a record cannot name `a\\nb.v`");
    for path in ["../L.v", "/L.v", "a//L.v", "./L.v", "a/.."] {
        assert_eq!(
            lemma("L", path),
            format!("`{path}` is no path below its folder")
        );
    }
    let other = RocqClaim::theorem("t", "S.v", ["../x.v".to_owned()]);
    assert_eq!(refused(other), "`../x.v` is no path below its folder");
    assert_eq!(
        refused(RocqClaim::comparison(Vec::new(), [])),
        "a comparison names its cases"
    );
    let cases = |name: &str| vec![(name.to_owned(), 1)];
    assert_eq!(
        refused(RocqClaim::comparison(cases("`"), [])),
        "a record cannot name ```"
    );
    for kind in [
        Kind::Core,
        Kind::Library,
        Kind::Row,
        Kind::Version,
        Kind::Axioms,
        Kind::RefusedErrors,
    ] {
        assert_eq!(
            refused(RocqClaim::comparison(cases("Step"), [key(kind, "x")])),
            format!("a claim names no {kind}: `x`")
        );
    }
}

#[test]
fn what_concerns_a_claim_besides_its_files() {
    let (tla, rocq) = (RocqSource::Tla, RocqSource::Rocq);
    let (comparison, lemma, theorem) = (
        ToyRocq::comparison(),
        ToyRocq::lemma_a(),
        ToyRocq::theorem(),
    );
    for shared in [
        key(Kind::Library, "Any.v"),
        key(Kind::Version, "rocq"),
        key(Kind::Axioms, "rocq-axioms.txt"),
        key(Kind::RefusedErrors, "conformance/refused/rocq.txt"),
    ] {
        for claim in [&comparison, &lemma, &theorem] {
            assert!(claim.concerns(&shared, tla), "{shared:?}");
        }
    }
    let of = |name: &str, kind, source| {
        [&comparison, &lemma, &theorem].map(|claim| claim.concerns(&key(kind, name), source))
    };
    assert_eq!(of("tla-rs", Kind::Version, tla), [true, false, false]);
    assert_eq!(of("proof.txt", Kind::Proof, tla), [true, false, false]);
    assert_eq!(of("proof.txt", Kind::Proof, rocq), [true, false, true]);
    assert_eq!(of("out/inv/B.v", Kind::Proof, tla), [false, false, true]);
    assert_eq!(of("Toy.tla", Kind::Module, tla), [true, false, false]);
    assert_eq!(of("out/Spec.v", Kind::Module, tla), [false; 3]);
}
