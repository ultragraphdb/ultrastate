// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::path::Path;

use ultrastate_receipts::{
    CoreConfig, CoreReceipt, SearchMode, Status, StillMode, Targets, PROVE_ROCQ, RUST,
};

use crate::utils_tests::toy_checkout::{RECORD, TOY};
use crate::utils_tests::toy_rocq::COUNTER_RECORD;
use crate::utils_tests::ToyRocq;

pub(super) const COUNTER_CORE: &str = "examples/counter/rocq/core.receipt.md";
pub(super) const TOY_CORE: &str = "examples/toy/rocq/core.receipt.md";
pub(super) const CORE_CARGO: &str = "[package]\nname = \"counter_core\"\nedition = \"2021\"\n";
pub(super) const TOY_CARGO: &str = "[package]\nname = \"toy_core\"\nedition = \"2021\"\n";

/// Populates `ToyRocq` with `rocq/step`, `conformance/refused/rust.txt`, and a sealed core receipt
/// for `counter` (native Rocq source).
pub(super) fn setup_counter_core() -> ToyRocq {
    let toy = ToyRocq::new();
    let _step = toy.checkout.put("rocq/step/Step.v", "(* step *)\n");
    let _cover = toy.checkout.put("rocq/step/Cover.v", "(* cover *)\n");
    let _rust = toy.checkout.put(RUST, "# planted core errors\n");
    let _cfg = toy.checkout.put(
        "examples/counter/rocq/core.txt",
        "crate counter_core\ninstance mkConstants 2 4\n",
    );
    let _manifest = toy
        .checkout
        .put("examples/counter/out/counter_core/Cargo.toml", CORE_CARGO);
    let _lib = toy.checkout.put(
        "examples/counter/out/counter_core/src/lib.rs",
        "#![no_std]\n#![forbid(unsafe_code)]\n",
    );
    let _check = toy.checkout.put(
        "examples/counter/out/counter_core/src/bin/check.rs",
        "fn main() {}\n",
    );
    counter_receipt(&toy).write(88_590, 18).unwrap();
    toy
}

pub(super) fn counter_receipt(toy: &ToyRocq) -> CoreReceipt {
    let root = toy.checkout.root();
    CoreReceipt::new(root.join("examples/counter"), root, None)
}

#[test]
fn core_config_parses_valid_and_rejects_invalid_inputs() {
    let parsed = CoreConfig::parse(
        "# header\ncrate\tlease_core\ncluster true\nset S\nsearch covering\n\
         covered Safe\nstill proved\nrestart Reset\ninstance mkConstants 2 10 3 100 # comment\n",
    )
    .unwrap();
    assert_eq!(parsed.crate_name(), "lease_core");
    assert_eq!(parsed.instance(), "mkConstants 2 10 3 100");
    assert_eq!(parsed.cluster_name(), Some("true"));
    assert_eq!(parsed.set_vars(), &["S".to_owned()]);
    assert_eq!(parsed.search_mode(), Some(SearchMode::Covering));
    assert_eq!(parsed.covered(), &["Safe".to_owned()]);
    assert_eq!(parsed.still_mode(), Some(&StillMode::Proved));
    let inv = CoreConfig::parse(
        "crate c\ninstance mkC 1\ncluster C\nsearch covering\nstill invariant Inv\n",
    )
    .unwrap();
    assert_eq!(
        inv.still_mode(),
        Some(&StillMode::Invariant("Inv".to_owned()))
    );
    let full_default = CoreConfig::parse("crate c\ninstance mkC 1\ncluster C\n").unwrap();
    assert_eq!(full_default.search_mode(), Some(SearchMode::Full));
    assert!(CoreConfig::parse("crate c\ninstance mkC 1\ncovered P\n")
        .unwrap_err()
        .to_string()
        .contains("requires `search covering`"));
    assert!(CoreConfig::parse("crate c\ninstance mkC 1\nsearch bad\n")
        .unwrap_err()
        .to_string()
        .contains("`full` or `covering`"));
    let cases = [
        ("instance mkConstants 1\n", "missing a `crate` line"),
        ("crate ok_core\n", "missing an `instance` line"),
        ("crate a\ncrate b\ninstance mk 1\n", "second `crate` line"),
        (
            "crate a\ninstance mk 1\ninstance mk 2\n",
            "second `instance` line",
        ),
        ("crate bad/name\ninstance mk 1\n", "invalid crate name"),
        ("crate 1core\ninstance mk 1\n", "invalid crate name"),
        ("crate a-b\ninstance mk 1\n", "invalid crate name"),
        ("crate _\ninstance mk 1\n", "invalid crate name"),
        ("crate\ninstance mk 1\n", "invalid crate name"),
        ("crate a\ninstance\n", "empty `instance` line"),
        ("crate a\ninstance mk `x`\n", "must not contain backticks"),
        (
            "crate a\ninstance mk 1. Local Definition x := 0\n",
            "integer or boolean literals",
        ),
        ("crate a\ninstance mk 1\nbogus x\n", "unknown directive"),
    ];
    for (text, wanted) in cases {
        let error = CoreConfig::parse(text).unwrap_err().to_string();
        assert!(error.contains(wanted), "for `{text}` got `{error}`");
    }
}

#[test]
fn core_config_rejects_invalid_cluster_directives() {
    let cases = [
        (
            "crate a\ninstance mk 1\ncluster A\ncluster B\n",
            "second `cluster` line",
        ),
        (
            "crate a\ninstance mk 1\nset s\nset s\n",
            "duplicate `set` entry",
        ),
        (
            "crate a\ninstance mk 1\nsearch full\nsearch full\n",
            "second `search` line",
        ),
        (
            "crate a\ninstance mk 1\nsearch covering\nstill proved\nstill proved\n",
            "second `still` line",
        ),
        (
            "crate a\ninstance mk 1\ncluster 1bad\n",
            "invalid cluster name",
        ),
        (
            "crate a\ninstance mk 1\nsearch covering\nstill computed extra\n",
            "`still` expects",
        ),
        (
            "crate a\ninstance mk 1\nsearch full extra\n",
            "`full` or `covering`",
        ),
    ];
    for (text, wanted) in cases {
        let error = CoreConfig::parse(text).unwrap_err().to_string();
        assert!(error.contains(wanted), "for `{text}` got `{error}`");
    }
}

#[test]
fn of_record_discovers_only_rocq_core_receipt_files() {
    let root = Path::new("/r");
    let of = |file: &str| CoreReceipt::of_record(Path::new(file), root, None);
    assert_eq!(
        of("/r/examples/e/rocq/core.receipt.md"),
        Some(CoreReceipt::new("/r/examples/e", root, None))
    );
    assert_eq!(
        of("/r/rocq/core.receipt.md"),
        Some(CoreReceipt::new("/r", root, None))
    );
    for file in [
        "/r/examples/e/proof/core.receipt.md",
        "/r/examples/e/rocq/rocq.receipt.md",
        "/r/examples/e/rocq/out/core.receipt.md",
        "/",
    ] {
        assert_eq!(of(file), None, "{file}");
    }
    let toy = ToyRocq::new();
    let _cfg = toy.checkout.put(
        "examples/counter/rocq/core.txt",
        "crate counter_core\ninstance mkConstants 2 4\n",
    );
    assert!(toy.checkout.open().core_receipts().is_empty());
}

#[test]
fn current_core_receipt_passes_check_status_and_targets() {
    let toy = setup_counter_core();
    let receipt = counter_receipt(&toy);
    assert_eq!(receipt.compare().unwrap().status(), Status::Current);
    assert_eq!(
        receipt.summary().unwrap(),
        "core `counter_core`: 88590 cases, 18 lemmas"
    );
    let opened = toy.checkout.open();
    assert_eq!(opened.core_receipts().len(), 1);
    assert!(opened.list_problems().unwrap().is_empty());
    let report = opened.report().unwrap();
    assert!(report.failures().is_empty(), "{}", report.text());
    assert!(report
        .text()
        .contains("core `counter_core`: 88590 cases, 18 lemmas"));
    assert_eq!(opened.targets(Targets::Cores).unwrap(), "[]");
    let (status_out, code) = toy.run(&format!("status {COUNTER_CORE}"));
    assert_eq!((code, status_out.as_str()), (0, "current\n"));
}

#[test]
fn missing_and_edited_core_receipts_are_reported() {
    {
        let toy = setup_counter_core();
        toy.checkout.remove(COUNTER_CORE);
        assert_eq!(
            counter_receipt(&toy).compare().unwrap().status(),
            Status::Missing
        );
        assert!(counter_receipt(&toy).summary().is_err());
    }
    {
        let toy = setup_counter_core();
        toy.checkout.edit(COUNTER_CORE);
        let cmp = counter_receipt(&toy).compare().unwrap();
        assert_eq!(cmp.status(), Status::Edited);
        assert!(cmp.problems()[0].contains("core.receipt.md was edited"));
        let report = toy.checkout.open().report().unwrap();
        assert!(report
            .failures()
            .iter()
            .any(|line| line.contains(&format!("{COUNTER_CORE} is edited: make {PROVE_ROCQ}"))));
        let json = toy.checkout.open().targets(Targets::Cores).unwrap();
        assert_eq!(
            json,
            format!(
                "[{{\"name\": \"counter\", \"target\": \"{PROVE_ROCQ}\", \"file\": \"{COUNTER_CORE}\"}}]"
            )
        );
        let (status_out, code) = toy.run(&format!("status {COUNTER_CORE}"));
        assert_eq!(code, 0);
        assert!(status_out.starts_with("edited\n"), "{status_out}");
    }
}

#[test]
fn step_lib_and_hand_changes_make_core_receipt_stale() {
    let cases = [
        ("rocq/step/Step.v", "(* edited step *)\n", "step/Step.v"),
        ("rocq/step/New.v", "(* added step *)\n", "step/New.v"),
        (
            "rocq/step/sub/Deep.v",
            "(* nested step *)\n",
            "step/sub/Deep.v",
        ),
        ("rocq/lib/Ranges.v", "(* edited lib *)\n", "lib/Ranges.v"),
        (
            "examples/counter/rocq/Spec.v",
            "(* edited spec *)\n",
            "Spec.v",
        ),
        ("rocq-axioms.txt", "ax\n", "rocq-axioms.txt"),
        ("rocq-version", "9.4.0\n", "rocq"),
        (
            "examples/counter/rocq/core/hand/Step_closed.v",
            "(* added hand *)\n",
            "core/hand/Step_closed.v",
        ),
    ];
    for (path, content, expected) in cases {
        let toy = setup_counter_core();
        let _file = toy.checkout.put(path, content);
        let cmp = counter_receipt(&toy).compare().unwrap();
        assert_eq!(cmp.status(), Status::Stale, "{path}");
        assert!(cmp.problems().iter().any(|p| p.contains(expected)));
    }
    {
        let toy = setup_counter_core();
        toy.checkout.remove("rocq/step/Cover.v");
        let cmp = counter_receipt(&toy).compare().unwrap();
        assert_eq!(cmp.status(), Status::Stale);
        assert!(cmp
            .problems()
            .iter()
            .any(|p| p.contains("step/Cover.v") && p.contains("not in the checkout")));
    }
    {
        let toy = setup_counter_core();
        let _hand = toy.checkout.put(
            "examples/counter/rocq/core/hand/sub/Step_closed.v",
            "(* hand *)\n",
        );
        counter_receipt(&toy).write(1, 1).unwrap();
        assert_eq!(
            counter_receipt(&toy).compare().unwrap().status(),
            Status::Current
        );
        toy.checkout
            .remove("examples/counter/rocq/core/hand/sub/Step_closed.v");
        let cmp = counter_receipt(&toy).compare().unwrap();
        assert_eq!(cmp.status(), Status::Stale);
        assert!(cmp
            .problems()
            .iter()
            .any(|p| p.contains("core/hand/sub/Step_closed.v")));
    }
}

#[test]
fn rust_txt_change_invalidates_only_core_receipt() {
    let toy = setup_counter_core();
    toy.checkout
        .append(RUST, "tampered-rust-arm\trefused\trocq\n");
    let cmp = counter_receipt(&toy).compare().unwrap();
    assert_eq!(cmp.status(), Status::Stale);
    assert!(cmp.problems().iter().any(|p| p.contains(RUST)));
    let opened = toy.checkout.open();
    let toy_row = opened.rows().iter().find(|r| r.file() == TOY).unwrap();
    assert_eq!(
        toy_row.compare(opened.root()).unwrap().status(),
        Status::Current
    );
    let proof = opened
        .proof_records()
        .into_iter()
        .find(|p| p.file().ends_with(RECORD))
        .unwrap();
    assert_eq!(
        proof.compare(opened.root()).unwrap().status(),
        Status::Current
    );
    assert_eq!(toy.counter().compare().unwrap().status(), Status::Current);
}

#[test]
fn stale_missing_or_edited_sibling_rocq_receipt_makes_core_stale() {
    {
        let toy = setup_counter_core();
        toy.checkout
            .append("examples/counter/rocq/Spec.v", "(* changed *)\n");
        let cmp = counter_receipt(&toy).compare().unwrap();
        assert_eq!(cmp.status(), Status::Stale);
        assert!(cmp
            .problems()
            .iter()
            .any(|p| p.contains("sibling `rocq.receipt.md` is stale")));
    }
    {
        let toy = setup_counter_core();
        toy.checkout.remove(COUNTER_RECORD);
        let cmp = counter_receipt(&toy).compare().unwrap();
        assert_eq!(cmp.status(), Status::Stale);
        assert!(cmp
            .problems()
            .iter()
            .any(|p| p.contains("sibling `rocq.receipt.md` is unchecked")));
    }
    {
        let toy = setup_counter_core();
        toy.checkout.edit(COUNTER_RECORD);
        let cmp = counter_receipt(&toy).compare().unwrap();
        assert_eq!(cmp.status(), Status::Stale);
        assert!(cmp
            .problems()
            .iter()
            .any(|p| p.contains("sibling `rocq.receipt.md` is edited")));
    }
}
