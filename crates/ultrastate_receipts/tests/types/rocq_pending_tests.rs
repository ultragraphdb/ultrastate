// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use ultrastate_receipts::{sha256, Kind};

use crate::utils_tests::ToyRocq;

#[test]
fn a_pending_claim_holds_the_files_as_they_were_and_what_counts_for_every_claim() {
    let toy = ToyRocq::inputs();
    let pending = toy.open().pending(ToyRocq::lemma_a()).unwrap();
    toy.checkout
        .append("examples/toy/rocq/out/inv/A.v", "more\n");
    assert_eq!(pending.claim(), &ToyRocq::lemma_a());
    let value = |kind, name: &str| {
        let key = (kind, name.to_owned());
        pending.values().get(&key).map(String::as_str)
    };
    assert_eq!(
        value(Kind::Proof, "out/inv/A.v"),
        Some(&*sha256("(* A *)\n"))
    );
    assert_eq!(
        value(Kind::Library, "Ranges.v"),
        Some(&*sha256("(* ranges *)\n"))
    );
    assert_eq!(value(Kind::Version, "rocq"), Some("9.3.1"));
    assert_eq!(value(Kind::Proof, "out/inv/B.v"), None);
}
