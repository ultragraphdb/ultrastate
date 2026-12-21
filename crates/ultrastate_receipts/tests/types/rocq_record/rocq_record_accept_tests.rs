// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use ultrastate_receipts::{RocqClaim, Status};

use crate::utils_tests::toy_rocq::ROCQ_RECORD;
use crate::utils_tests::ToyRocq;

#[test]
fn each_accepted_claim_is_in_the_file_before_the_next() {
    let toy = ToyRocq::inputs();
    let mut record = toy.open();
    let mut wanted = Vec::new();
    // In another order than the record's.
    for claim in ToyRocq::claims().into_iter().rev() {
        let pending = record.pending(claim.clone()).unwrap();
        record.accept(pending).unwrap();
        wanted.insert(0, claim);
        assert_eq!(toy.open().known(), wanted);
        let partial = record.proof().file().with_extension("md.partial");
        assert!(!partial.exists());
    }
    assert_eq!(toy.compare(), (Status::Current, Vec::new()));
    let same = ToyRocq::new();
    assert_eq!(
        toy.checkout.read(ROCQ_RECORD),
        same.checkout.read(ROCQ_RECORD)
    );
}

#[test]
fn a_claim_takes_the_place_of_the_one_of_its_name() {
    let toy = ToyRocq::new();
    let _file = toy
        .checkout
        .put("examples/toy/rocq/hand/A_Tick.v", "(* by hand *)\n");
    let mut record = toy.open();
    let by_hand = RocqClaim::lemma("A_Tick", "hand/A_Tick.v", ["out/Spec.v".to_owned()]).unwrap();
    let pending = record.pending(by_hand.clone()).unwrap();
    record.accept(pending).unwrap();
    assert_eq!(record.known().len(), 4);
    assert!(toy.open().known().contains(&by_hand));
    assert!(!toy.open().known().contains(&ToyRocq::lemma_a()));
}

#[test]
fn accepting_a_claim_drops_the_stale_ones_too() {
    let toy = ToyRocq::new();
    toy.checkout.append("rocq/lib/Ranges.v", "changed\n");
    let mut record = toy.open();
    assert_eq!((record.known().len(), record.dropped().len()), (0, 4));
    let pending = record.pending(ToyRocq::lemma_b()).unwrap();
    record.accept(pending).unwrap();
    assert!(!record.drop_stale().unwrap());
    assert_eq!(toy.known(), ["B_Tick"]);
}

#[test]
fn a_file_that_changed_while_rocq_ran() {
    for (path, what) in [
        ("examples/toy/rocq/out/inv/A.v", "Proof `out/inv/A.v`"),
        ("rocq/lib/Ranges.v", "Library `Ranges.v`"),
        ("rocq/lib/New.v", "Library `New.v`"),
        ("rocq-axioms.txt", "Axioms `rocq-axioms.txt`"),
    ] {
        let toy = ToyRocq::new();
        let before = toy.checkout.read(ROCQ_RECORD);
        let mut record = toy.open();
        let pending = record.pending(ToyRocq::lemma_a()).unwrap();
        let _file = toy.checkout.put(path, "(* changed *)\n");
        let error = record.accept(pending).unwrap_err().to_string();
        assert_eq!(
            error,
            format!("{what} changed while Rocq ran: the claim is not recorded")
        );
        assert_eq!(toy.checkout.read(ROCQ_RECORD), before);
        assert_eq!(record.known(), ToyRocq::claims());
    }
    let toy = ToyRocq::new();
    let mut record = toy.open();
    let pending = record.pending(ToyRocq::lemma_a()).unwrap();
    toy.checkout.remove("examples/toy/rocq/ToyInvariant.tla");
    std::fs::remove_dir_all(toy.checkout.root().join("examples/toy/spec")).unwrap();
    toy.checkout
        .append("examples/toy/rocq/proof.txt", "source rocq\n");
    let error = record.accept(pending).unwrap_err().to_string();
    assert!(error.starts_with("Proof `proof.txt` changed "), "{error}");
}

#[test]
fn a_claim_on_a_file_as_it_was_before_a_change() {
    let toy = ToyRocq::new();
    let mut record = toy.open();
    // The conjunct changes while the gate runs, and the second lemma is proved on the new text.
    toy.checkout
        .append("examples/toy/rocq/out/inv/B.v", "changed\n");
    let pending = record.pending(ToyRocq::lemma_b()).unwrap();
    record.accept(pending).unwrap();
    assert_eq!(toy.known(), ["comparison", "A_Tick", "B_Tick"]);
    assert_eq!(toy.compare().1, Vec::<String>::new());
}

#[test]
fn a_claim_on_a_file_the_checkout_lacks() {
    let toy = ToyRocq::inputs();
    let record = toy.open();
    let claim = RocqClaim::lemma("L", "hand/L.v", []).unwrap();
    let error = record.pending(claim).unwrap_err().to_string();
    assert_eq!(error, "the checkout has no Proof `hand/L.v`");
}
