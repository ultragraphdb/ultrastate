// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use ultrastate_receipts::{CrateReceipt, ProofRecord, Status};

use crate::utils_tests::toy_checkout::{FAR, RECORD, TOY};
use crate::utils_tests::ToyCheckout;

fn why(checkout: &ToyCheckout, name: &str, status: Status, of_record: Status) -> Option<String> {
    let record = checkout.root().join(RECORD);
    CrateReceipt::new(checkout.root().join(name))
        .proof_of(status, &record, of_record)
        .unwrap()
}

#[test]
fn the_constants_of_a_receipt() {
    let checkout = ToyCheckout::new();
    let receipt = CrateReceipt::new(checkout.root().join(TOY));
    assert_eq!(
        receipt.constants().unwrap().as_deref(),
        Some("N = 3, Buggy = FALSE")
    );
    checkout.seal(TOY, "- Bounds: N = 3", "- Bounds: \n- Bounds: N = 4");
    assert_eq!(
        receipt.constants().unwrap().as_deref(),
        Some("N = 4, Buggy = FALSE")
    );
    checkout.seal(FAR, "- Bounds: N = 3, Buggy = FALSE\n", "");
    assert_eq!(
        CrateReceipt::new(checkout.root().join(FAR))
            .constants()
            .unwrap(),
        None
    );
    assert_eq!(
        CrateReceipt::new(checkout.root().join("none.receipt.md"))
            .constants()
            .unwrap(),
        None
    );
}

#[test]
fn why_a_crate_is_not_proved() {
    let checkout = ToyCheckout::new();
    let current = Status::Current;
    assert_eq!(
        why(&checkout, TOY, current, Status::NoProof).as_deref(),
        Some("no proof")
    );
    assert_eq!(
        why(&checkout, TOY, current, Status::Unchecked).as_deref(),
        Some("proof not checked: it has no record")
    );
    assert_eq!(
        why(&checkout, TOY, current, Status::Edited).as_deref(),
        Some("not proved: the proof's record is edited")
    );
    assert_eq!(
        why(&checkout, TOY, Status::Missing, Status::Stale).as_deref(),
        Some("not proved: the proof's record is stale")
    );
    assert_eq!(
        why(&checkout, TOY, Status::Stale, current).as_deref(),
        Some("not proved: the receipt is stale")
    );
    assert_eq!(why(&checkout, TOY, current, current), None);
    checkout.seal(FAR, "- Bounds: N = 3, Buggy = FALSE\n", "");
    assert_eq!(
        why(&checkout, FAR, current, current).as_deref(),
        Some("not proved: the receipt names no constants")
    );
}

#[test]
fn a_proof_over_other_modules() {
    let checkout = ToyCheckout::new();
    checkout.seal(RECORD, "- Module `Lib.tla`: `", "- Module `Lib.tla`: `0");
    assert_eq!(
        why(&checkout, TOY, Status::Current, Status::Current).as_deref(),
        Some("not proved: the proof rests on another Lib.tla")
    );
    checkout.seal(RECORD, "- Module `Toy.tla`: `", "- Module `Toy.tla`: `0");
    assert_eq!(
        why(&checkout, TOY, Status::Current, Status::Current).as_deref(),
        Some("not proved: the proof rests on another Lib.tla, Toy.tla")
    );
    checkout.seal(RECORD, "- Module `Toy.tla`", "- Module `Other.tla`");
    checkout.seal(RECORD, "- Module `Lib.tla`", "- Module `More.tla`");
    assert_eq!(
        why(&checkout, TOY, Status::Current, Status::Current).as_deref(),
        Some("not proved: the receipt and the proof's record name no module in common")
    );
    checkout.remove(RECORD);
    assert_eq!(
        ProofRecord::new(checkout.root().join("examples/toy"))
            .compare(checkout.root())
            .unwrap()
            .status(),
        Status::Unchecked
    );
    assert_eq!(
        why(&checkout, TOY, Status::Current, Status::Current).as_deref(),
        Some("not proved: the receipt and the proof's record name no module in common")
    );
}
