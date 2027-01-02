// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use ultrastate_receipts::{RocqProof, RocqRecord, RocqSource, Status};

use crate::utils_tests::toy_rocq::ROCQ;
use crate::utils_tests::ToyRocq;

/// Asserts that a claim of the proof can neither be recorded nor be current, for the reason that
/// ends in `why`.
fn assert_refused(toy: &ToyRocq, proof: &RocqProof, why: &str) {
    let error = RocqRecord::open(proof.clone()).unwrap_err().to_string();
    assert!(error.ends_with(why), "{error}");
    let comparison = proof.compare().unwrap();
    assert_eq!(comparison.status(), Status::Stale);
    assert_eq!(comparison.problems(), [error]);
    assert_eq!(toy.run("check").1, 1);
}

#[test]
fn the_files_of_the_proof_and_of_the_library() {
    let toy = ToyRocq::new();
    assert_eq!(
        toy.proof().library_files().unwrap(),
        ["Ranges.v", "more/Majority.v"]
    );
    assert_eq!(
        toy.counter().proof_files().unwrap(),
        ["Safety.v", "Spec.v", "Witness.v", "hand/Step_ok.v"]
    );
}

#[test]
fn two_files_of_one_name_are_refused() {
    for (path, other) in [
        ("Tactic.v", "out/Tactic.v and Tactic.v have one name"),
        ("Facts/A.v", "out/inv/A.v and Facts/A.v have one name"),
        (
            "out/inv/A_Tick.v",
            "out/inv/A_Tick.v and out/attempt1/A_Tick.v have one name",
        ),
        ("hand/Spec.v", "out/Spec.v and hand/Spec.v have one name"),
        (
            "Ranges.v",
            "Ranges.v and the library's Ranges.v have one name",
        ),
        (
            "hand/Majority.v",
            "hand/Majority.v and the library's more/Majority.v have one name",
        ),
        (
            "out/attempt1/more/A_Tick.v",
            "out/attempt1/more/A_Tick.v and out/attempt1/A_Tick.v have one name",
        ),
        (
            "out/attemptx/A_Tick.v",
            "out/attemptx/A_Tick.v and out/attempt1/A_Tick.v have one name",
        ),
    ] {
        let toy = ToyRocq::new();
        let _file = toy
            .checkout
            .put(&format!("{ROCQ}/{path}"), "(* another *)\n");
        assert_refused(&toy, &toy.proof(), other);
    }
}

#[test]
fn the_attempts_at_a_lemma_share_its_name() {
    let toy = ToyRocq::new();
    for path in [
        "out/attempt2/A_Tick.v",
        "out/attempt10/A_Tick.v",
        "hand/A_Tick.v",
    ] {
        let _file = toy
            .checkout
            .put(&format!("{ROCQ}/{path}"), "(* another *)\n");
    }
    assert_eq!(toy.compare(), (Status::Current, Vec::new()));
}

#[test]
fn a_library_below_the_proof_is_no_part_of_it() {
    let toy = ToyRocq::inputs();
    let root = toy.checkout.root();
    let _step = toy.checkout.put("rocq/step/Step.v", "(* step *)\n");
    let proof = RocqProof::new(root, root, None);
    assert_eq!(proof.proof_files().unwrap(), Vec::<String>::new());
    assert!(proof.check_names().is_ok());
}

#[test]
fn core_hand_files_are_excluded_from_rocq_proof_files() {
    let toy = ToyRocq::new();
    let _spec = toy
        .checkout
        .put("examples/counter/rocq/core/hand/Spec.v", "(* hand *)\n");
    let _closed = toy.checkout.put(
        "examples/counter/rocq/core/hand/Step_closed.v",
        "(* hand *)\n",
    );
    let _cluster_hand = toy.checkout.put(
        "examples/counter/rocq/cluster/hand/Covered_P.v",
        "(* hand *)\n",
    );
    let counter = toy.counter();
    assert_eq!(
        counter.proof_files().unwrap(),
        ["Safety.v", "Spec.v", "Witness.v", "hand/Step_ok.v"]
    );
    assert!(counter.check_names().is_ok());
}

#[test]
fn the_source_is_declared_and_no_module_may_lie_beside_it() {
    let toy = ToyRocq::new();
    assert_eq!(toy.proof().source().unwrap(), RocqSource::Tla);
    assert_eq!(toy.counter().source().unwrap(), RocqSource::Rocq);
    toy.checkout
        .append(&format!("{ROCQ}/proof.txt"), "source rocq\n");
    assert_refused(&toy, &toy.proof(), "/rocq/ToyInvariant.tla");
    let _beside = toy.checkout.put("examples/counter/rocq/a/M.tla", "");
    let error = toy.counter().source().unwrap_err().to_string();
    assert!(
        error.contains("/proof.txt says `source rocq`, but there is "),
        "{error}"
    );
    toy.checkout.remove("examples/counter/rocq/a/M.tla");
    let _specified = toy.checkout.put("examples/counter/spec/M.tla", "");
    assert_refused(&toy, &toy.counter(), "/spec/M.tla");
    toy.checkout.remove(&format!("{ROCQ}/proof.txt"));
    assert_eq!(toy.proof().source().unwrap(), RocqSource::Tla);
}
