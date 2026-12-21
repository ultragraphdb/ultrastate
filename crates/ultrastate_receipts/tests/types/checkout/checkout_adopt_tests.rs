// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::path::PathBuf;

use ultrastate_receipts::{ScheduledReceipt, Targets};

use crate::utils_tests::toy_checkout::{EVERY, FAR, OTHER, PLAIN, RECORD, SCHEDULED, SPEC, TOY};
use crate::utils_tests::{Scratch, ToyCheckout};

/// A folder of kept records beside the checkout.
struct Kept {
    scratch: Scratch,
}

impl Kept {
    fn new() -> Self {
        Self {
            scratch: Scratch::new(),
        }
    }

    fn keep(&self, checkout: &ToyCheckout, names: &[&str]) {
        for name in names {
            let _file = self.scratch.put(name, &checkout.read(name));
        }
    }

    fn folder(&self) -> PathBuf {
        self.scratch.root().to_path_buf()
    }
}

/// Adopts the kept records, and checks the matrix of stale receipts agrees with the report.
fn adopt(checkout: &ToyCheckout, kept: &Kept) -> Vec<String> {
    let adopted = checkout.open().adopt(&kept.folder()).unwrap();
    let stale = checkout.open().targets(Targets::Stale).unwrap();
    let not_current = checkout
        .states()
        .iter()
        .filter(|(name, state)| state != "current" && name != RECORD)
        .count();
    assert_eq!(stale.matches("{\"name\"").count(), not_current);
    adopted
}

#[test]
fn a_missing_folder() {
    let checkout = ToyCheckout::new();
    let adopted = checkout
        .open()
        .adopt(&checkout.root().join("none"))
        .unwrap();
    assert!(adopted.is_empty());
}

#[test]
fn a_current_one_over_one_that_is_not() {
    let (checkout, kept) = (ToyCheckout::new(), Kept::new());
    kept.keep(&checkout, &EVERY);
    checkout.edit(TOY);
    checkout.remove(OTHER);
    checkout.seal(FAR, "Core `toy_far`", "Core `toy`");
    checkout.seal(RECORD, "bbbb", "dddd");
    checkout.remove(SCHEDULED);
    let mut adopted = adopt(&checkout, &kept);
    checkout.assert_not_current(&[], "stale");
    adopted.sort();
    let mut wanted: Vec<String> = EVERY
        .iter()
        .filter(|name| **name != PLAIN)
        .map(|name| format!("adopted {name}, current"))
        .collect();
    wanted.sort();
    assert_eq!(adopted, wanted);
}

#[test]
fn the_first_record_of_a_proof() {
    let (checkout, kept) = (ToyCheckout::new(), Kept::new());
    kept.keep(&checkout, &[RECORD]);
    checkout.remove(RECORD);
    let _adopted = adopt(&checkout, &kept);
    checkout.assert_not_current(&[], "stale");
}

#[test]
fn not_over_a_current_one() {
    let (checkout, kept) = (ToyCheckout::new(), Kept::new());
    kept.keep(&checkout, &[TOY]);
    checkout.seal(TOY, "Threads: 1", "Threads: 2");
    let _adopted = adopt(&checkout, &kept);
    assert!(checkout.read(TOY).contains("Threads: 2"));
}

#[test]
fn not_one_that_is_stale_or_edited() {
    let (checkout, kept) = (ToyCheckout::new(), Kept::new());
    checkout.edit(OTHER);
    kept.keep(&checkout, &[TOY, OTHER, RECORD]);
    checkout.restore(OTHER);
    checkout.append(&format!("{SPEC}/Toy.tla"), "\\* more\n");
    checkout.seal(TOY, "Threads: 1", "Threads: 2");
    checkout.remove(OTHER);
    checkout.seal(RECORD, "| 2 |", "| 3 |");
    let ours = (checkout.read(TOY), checkout.read(RECORD));
    assert!(adopt(&checkout, &kept).is_empty());
    assert_eq!((checkout.read(TOY), checkout.read(RECORD)), ours);
    assert!(!checkout.root().join(OTHER).exists());
}

#[test]
fn a_receipt_of_the_gate_with_fewer_stale_rows() {
    let (checkout, kept) = (ToyCheckout::new(), Kept::new());
    checkout.keep_entries(&["MCToy"]);
    kept.keep(&checkout, &[SCHEDULED]);
    checkout.keep_entries(&[]);
    assert_eq!(
        adopt(&checkout, &kept),
        [format!("adopted {SCHEDULED}, stale")]
    );
    let rows = ScheduledReceipt::new(checkout.root()).compare().unwrap();
    assert_eq!(rows.stale_rows(), ["MCOther"]);
}

#[test]
fn not_a_receipt_of_the_gate_with_as_many_stale_rows_or_an_edited_one() {
    let (checkout, kept) = (ToyCheckout::new(), Kept::new());
    checkout.keep_entries(&["MCToy"]);
    kept.keep(&checkout, &[SCHEDULED]);
    checkout.restore(SCHEDULED);
    checkout.keep_entries(&["MCOther"]);
    assert!(adopt(&checkout, &kept).is_empty());
    let _file = kept.scratch.put(SCHEDULED, "# edited\n");
    assert!(adopt(&checkout, &kept).is_empty());
    let rows = ScheduledReceipt::new(checkout.root()).compare().unwrap();
    assert_eq!(rows.stale_rows(), ["MCToy"]);
}

#[test]
fn a_file_the_list_does_not_name() {
    let (checkout, kept) = (ToyCheckout::new(), Kept::new());
    let _file = kept
        .scratch
        .put("examples/toy/out/more.receipt.md", &checkout.read(TOY));
    assert!(adopt(&checkout, &kept).is_empty());
    assert!(checkout.open().report().unwrap().failures().is_empty());
}
