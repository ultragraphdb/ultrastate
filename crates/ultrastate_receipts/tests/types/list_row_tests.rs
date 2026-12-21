// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use ultrastate_receipts::{ListRow, Status};

use crate::utils_tests::toy_checkout::{FAR, SCHEDULED, TOY};
use crate::utils_tests::ToyCheckout;

#[test]
fn a_row_names_its_receipt_and_targets() {
    let row = ListRow::new(FAR, "check-far", ListRow::NO_TARGET, false);
    assert_eq!(
        (row.file(), row.write(), row.verify(), row.fails()),
        (FAR, "check-far", "-", false)
    );
    assert_eq!(row.name(), "toy_far.exploration");
    assert!(!row.scheduled());
    let scheduled = ListRow::new(SCHEDULED, "conformance", "conformance-all", false);
    assert!(scheduled.scheduled());
    assert_eq!(scheduled.name(), "scheduled.receipt");
}

#[test]
fn a_row_compares_its_receipt_and_knows_its_crate() {
    let checkout = ToyCheckout::new();
    let toy = ListRow::new(TOY, "receipt-toy", "verify-receipt-toy", true);
    assert_eq!(
        toy.compare(checkout.root()).unwrap().status(),
        Status::Current
    );
    assert!(toy.committed(checkout.root()));
    let scheduled = ListRow::new(SCHEDULED, "conformance", "conformance-all", false);
    assert_eq!(
        scheduled.compare(checkout.root()).unwrap().status(),
        Status::Current
    );
    assert!(!scheduled.committed(checkout.root()));
    assert!(!ListRow::new(FAR, "check-far", "-", false).committed(checkout.root()));
}
