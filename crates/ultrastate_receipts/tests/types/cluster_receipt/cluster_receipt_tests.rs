// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::path::Path;

use ultrastate_receipts::{
    Checkout, ClusterReceipt, ClusterResult, Command, PropertyStatus, SearchMode, Status, Targets,
    CLUSTER,
};

use crate::utils_tests::toy_cluster_gate::ToyClusterGate;

const COVERING_CORE_TXT: &str =
    "crate counter_core\ncluster CounterCluster\nset full\nsearch covering\ncovered FullIsFull\nstill proved\ninstance mkConstants 2 2\n";

fn sample_covering_result() -> ClusterResult {
    ClusterResult::new(
        SearchMode::Covering,
        3,
        1,
        5,
        "kept=3, visited=4, expanded=3, controls=3, events=5, steps=5, depth=2".to_owned(),
        Some("Next_covers".to_owned()),
        vec![
            (
                "FullIsFull".to_owned(),
                PropertyStatus::CoveredBy("FullIsFull_covered".to_owned()),
            ),
            ("HeardOfFull".to_owned(), PropertyStatus::NotCovered),
        ],
    )
}

#[test]
fn property_status_round_trip_and_refusals() {
    for (raw, expected) in [
        ("explored", PropertyStatus::Explored),
        (
            "covered by FullIsFull_covered",
            PropertyStatus::CoveredBy("FullIsFull_covered".to_owned()),
        ),
        ("not covered", PropertyStatus::NotCovered),
        ("not explored", PropertyStatus::NotExplored),
    ] {
        let parsed = PropertyStatus::parse(raw).unwrap();
        assert_eq!(parsed, expected);
        assert_eq!(parsed.to_string(), raw);
    }
    for bad in ["", "unknown", "covered by ", "covered by 123bad", "covered"] {
        assert!(PropertyStatus::parse(bad).is_err(), "accepted `{bad}`");
    }
}

#[test]
fn cluster_result_rejects_wall_time_and_bad_conditions() {
    let toy = ToyClusterGate::new(COVERING_CORE_TXT);
    let receipt = ClusterReceipt::new(toy.example(), toy.root(), None);
    let with_sec = ClusterResult::new(
        SearchMode::Covering,
        3,
        1,
        5,
        "kept=3, sec=1".to_owned(),
        Some("Next_covers".to_owned()),
        vec![],
    );
    assert!(receipt.seal(&with_sec).is_err());
    let wrong_cond = ClusterResult::new(
        SearchMode::Full,
        3,
        1,
        5,
        "states=3".to_owned(),
        Some("Next_covers".to_owned()),
        vec![],
    );
    assert!(receipt.seal(&wrong_cond).is_err());
    let missing_cond = ClusterResult::new(
        SearchMode::Covering,
        3,
        1,
        5,
        "kept=3".to_owned(),
        None,
        vec![],
    );
    assert!(receipt.seal(&missing_cond).is_err());
}

#[test]
fn cluster_result_rejects_bad_search_counts_and_duplicates() {
    let toy = ToyClusterGate::new(COVERING_CORE_TXT);
    let receipt = ClusterReceipt::new(toy.example(), toy.root(), None);
    let leading_sec = ClusterResult::new(
        SearchMode::Covering,
        3,
        1,
        5,
        "sec=0, kept=3".to_owned(),
        Some("Next_covers".to_owned()),
        vec![],
    );
    let wrong_search = ClusterResult::new(
        SearchMode::Full,
        3,
        1,
        5,
        "states=3".to_owned(),
        None,
        vec![],
    );
    let zero_states = ClusterResult::new(
        SearchMode::Covering,
        0,
        1,
        0,
        "kept=0".to_owned(),
        Some("Next_covers".to_owned()),
        vec![],
    );
    let zero_files = ClusterResult::new(
        SearchMode::Covering,
        3,
        0,
        5,
        "kept=3".to_owned(),
        Some("Next_covers".to_owned()),
        vec![],
    );
    let dup_props = ClusterResult::new(
        SearchMode::Covering,
        3,
        1,
        5,
        "kept=3".to_owned(),
        Some("Next_covers".to_owned()),
        vec![
            ("FullIsFull".to_owned(), PropertyStatus::NotCovered),
            ("FullIsFull".to_owned(), PropertyStatus::NotCovered),
        ],
    );
    for bad in [
        leading_sec,
        wrong_search,
        zero_states,
        zero_files,
        dup_props,
    ] {
        assert!(receipt.seal(&bad).is_err(), "accepted {bad:?}");
    }
}

#[test]
fn of_record_matches_only_rocq_cluster_receipt() {
    let root = Path::new("/r");
    let ok = ClusterReceipt::of_record(
        Path::new("/r/examples/a/rocq/cluster.receipt.md"),
        root,
        None,
    );
    assert!(ok.is_some());
    assert_eq!(ok.unwrap().example(), Path::new("/r/examples/a"));
    assert!(ClusterReceipt::of_record(
        Path::new("/r/examples/a/other/cluster.receipt.md"),
        root,
        None
    )
    .is_none());
    assert!(
        ClusterReceipt::of_record(Path::new("/r/examples/a/rocq/core.receipt.md"), root, None)
            .is_none()
    );
}

#[test]
fn seal_compare_missing_edited_and_current() {
    let toy = ToyClusterGate::new(COVERING_CORE_TXT);
    let receipt = ClusterReceipt::new(toy.example(), toy.root(), None);
    assert_eq!(receipt.compare().unwrap().status(), Status::Missing);

    receipt.write(&sample_covering_result()).unwrap();
    let cmp = receipt.compare().unwrap();
    assert_eq!(cmp.status(), Status::Current, "{:?}", cmp.problems());
    assert!(receipt.summary().unwrap().contains("counter_core"));

    let edited = toy
        .read("examples/demo/rocq/cluster.receipt.md")
        .replace("StatesKept: `3`", "StatesKept: `9`");
    let _p = toy.put("examples/demo/rocq/cluster.receipt.md", &edited);
    assert_eq!(receipt.compare().unwrap().status(), Status::Edited);
}

#[test]
fn cluster_inputs_isolate_cluster_hand_lib_and_refused_list() {
    for (rel, rocq_stays_current, core_stays_current) in [
        ("rocq/cluster/Covering.v", true, true),
        (
            "examples/demo/rocq/cluster/hand/Covered_FullIsFull.v",
            true,
            true,
        ),
        (CLUSTER, true, true),
        ("examples/demo/rocq/Exec.v", false, false),
        ("examples/demo/out/counter_core/src/lib.rs", true, false),
        ("examples/demo/out/counter_core/build.rs", true, false),
        ("rocq-version", false, false),
        ("rocq-axioms.txt", false, false),
    ] {
        let toy = ToyClusterGate::new(COVERING_CORE_TXT);
        let receipt = ClusterReceipt::new(toy.example(), toy.root(), None);
        receipt.write(&sample_covering_result()).unwrap();
        assert_eq!(
            receipt.compare().unwrap().status(),
            Status::Current,
            "{rel}"
        );

        let content = if rel == "rocq-version" {
            "9.9.9\n"
        } else {
            "(* changed *)\n"
        };
        let _p = toy.put(rel, content);
        assert_eq!(
            receipt.compare().unwrap().status(),
            Status::Stale,
            "expected cluster receipt stale for `{rel}`"
        );
        assert_eq!(
            receipt.rocq_proof().compare().unwrap().status() == Status::Current,
            rocq_stays_current,
            "unexpected rocq receipt status for `{rel}`"
        );
        assert_eq!(
            receipt.core_receipt().compare().unwrap().status() == Status::Current,
            core_stays_current,
            "unexpected core receipt status for `{rel}`"
        );
    }
}

#[test]
fn build_key_and_stale_sibling_core_invalidate_cluster_receipt() {
    let toy = ToyClusterGate::new(COVERING_CORE_TXT);
    let receipt = ClusterReceipt::new(toy.example(), toy.root(), None);
    receipt.write(&sample_covering_result()).unwrap();

    let manifest = toy.read("examples/demo/out/counter_core/Cargo.toml");
    let _p = toy.put(
        "examples/demo/out/counter_core/Cargo.toml",
        &manifest.replace(
            "version = \"0.1.0\"",
            "version = \"0.1.0\"\nbuild = \"build.rs\"",
        ),
    );
    assert_eq!(receipt.compare().unwrap().status(), Status::Stale);

    let toy2 = ToyClusterGate::new(COVERING_CORE_TXT);
    let r2 = ClusterReceipt::new(toy2.example(), toy2.root(), None);
    r2.write(&sample_covering_result()).unwrap();
    std::fs::remove_file(toy2.example().join("rocq/core.receipt.md")).unwrap();
    let cmp = r2.compare().unwrap();
    assert_eq!(cmp.status(), Status::Stale);
    assert!(
        cmp.problems()
            .iter()
            .any(|p| p.contains("sibling `core.receipt.md` is missing")),
        "{:?}",
        cmp.problems()
    );
}

#[test]
fn checkout_discovers_reports_and_targets_clusters() {
    let toy = ToyClusterGate::new(COVERING_CORE_TXT);
    let _tsv = toy.put("conformance/receipts.tsv", "file\twrite\tverify\tpush\n");
    let _mk = toy.put("makefile", "");
    let receipt = ClusterReceipt::new(toy.example(), toy.root(), None);
    receipt.write(&sample_covering_result()).unwrap();

    let checkout = Checkout::open(toy.root()).unwrap();
    assert_eq!(checkout.cluster_receipts().len(), 1);
    assert!(checkout.list_problems().unwrap().is_empty());
    let report = checkout.report().unwrap();
    assert!(report.failures().is_empty(), "{:?}", report.failures());
    assert!(report.text().contains("cluster.receipt.md"));
    assert_eq!(checkout.targets(Targets::Clusters).unwrap(), "[]");

    let _p = toy.put("rocq/cluster/Covering.v", "(* edited *)\n");
    let checkout2 = Checkout::open(toy.root()).unwrap();
    let report2 = checkout2.report().unwrap();
    assert!(
        report2
            .failures()
            .iter()
            .any(|f| f.contains("cluster.receipt.md is stale")),
        "{:?}",
        report2.failures()
    );
    let json = checkout2.targets(Targets::Clusters).unwrap();
    assert!(json.contains("\"target\": \"check-rocq-proofs\""), "{json}");
    assert!(json.contains("cluster.receipt.md"), "{json}");

    let args = vec![
        "--root".to_owned(),
        toy.root().to_string_lossy().into_owned(),
        "status".to_owned(),
        receipt.file().to_string_lossy().into_owned(),
    ];
    let cmd = Command::parse(&args, toy.root()).unwrap();
    let (mut inp, mut out, mut err) = (std::io::empty(), Vec::new(), Vec::new());
    let code = cmd.run(&mut inp, &mut out, &mut err).unwrap();
    assert_eq!(code, 0);
    assert!(String::from_utf8_lossy(&out).starts_with("stale\n"));
}

#[test]
fn getters_cluster_library_and_root_title_work() {
    let toy = ToyClusterGate::new(COVERING_CORE_TXT);
    let receipt = ClusterReceipt::new(toy.example(), toy.root(), None);
    assert_eq!(receipt.config_file(), toy.example().join("rocq/core.txt"));
    assert_eq!(
        receipt.crate_folder("counter_core").unwrap(),
        toy.example().join("out/counter_core")
    );
    let sample = sample_covering_result();
    assert_eq!(sample.successors(), 5);

    let alt_lib = toy.root().join("alt/lib");
    std::fs::create_dir_all(&alt_lib).unwrap();
    let r_lib = ClusterReceipt::new(toy.example(), toy.root(), Some(&alt_lib));
    assert_eq!(r_lib.cluster_library(), toy.root().join("alt/cluster"));

    let custom_no_sib = toy.root().join("custom/shared");
    std::fs::create_dir_all(&custom_no_sib).unwrap();
    let r_no_sib = ClusterReceipt::new(toy.example(), toy.root(), Some(&custom_no_sib));
    assert_eq!(r_no_sib.cluster_library(), toy.root().join("rocq/cluster"));

    let custom_with_sib = toy.root().join("withsib/shared");
    let custom_cluster = toy.root().join("withsib/cluster");
    std::fs::create_dir_all(&custom_with_sib).unwrap();
    std::fs::create_dir_all(&custom_cluster).unwrap();
    let r_sib = ClusterReceipt::new(toy.example(), toy.root(), Some(&custom_with_sib));
    assert_eq!(r_sib.cluster_library(), custom_cluster);

    let root_toy = ToyClusterGate::new(COVERING_CORE_TXT);
    let root_dir = root_toy.example();
    let root_receipt =
        ClusterReceipt::new(root_dir, root_dir, Some(&root_toy.root().join("rocq/lib")));
    let _c = root_toy.put("examples/demo/rocq-version", &root_toy.read("rocq-version"));
    let _a = root_toy.put("examples/demo/rocq-axioms.txt", "");
    let _cl = root_toy.put(&format!("examples/demo/{CLUSTER}"), &root_toy.read(CLUSTER));
    let root_sealed = root_receipt.seal(&sample_covering_result()).unwrap();
    assert!(
        root_sealed.starts_with("# Rocq cluster receipt of `.`\n"),
        "{root_sealed}"
    );
}

#[test]
fn validate_result_rejects_bad_sweep_and_property_name() {
    let toy = ToyClusterGate::new(COVERING_CORE_TXT);
    let receipt = ClusterReceipt::new(toy.example(), toy.root(), None);
    for bad_sweep in ["kept=3\nnext", "kept=3\rnext", "kept=`3`", ""] {
        let bad = ClusterResult::new(
            SearchMode::Covering,
            3,
            1,
            5,
            bad_sweep.to_owned(),
            Some("Next_covers".to_owned()),
            vec![],
        );
        assert!(receipt.seal(&bad).is_err(), "accepted `{bad_sweep:?}`");
    }
    let bad_prop = ClusterResult::new(
        SearchMode::Covering,
        3,
        1,
        5,
        "kept=3".to_owned(),
        Some("Next_covers".to_owned()),
        vec![("bad`name".to_owned(), PropertyStatus::NotCovered)],
    );
    assert!(receipt.seal(&bad_prop).is_err());
}

#[test]
fn compare_meta_catches_tampered_fields() {
    let toy = ToyClusterGate::new(COVERING_CORE_TXT);
    let receipt = ClusterReceipt::new(toy.example(), toy.root(), None);
    let sealed = receipt.seal(&sample_covering_result()).unwrap();
    assert!(
        sealed.starts_with("# Rocq cluster receipt of `examples/demo`\n"),
        "{sealed}"
    );
    let body = sealed.rsplit_once("\nContent:").unwrap().0;
    let reseal = |s: &str| {
        let mut inp = s.as_bytes();
        let mut out = Vec::new();
        let mut err = Vec::new();
        let cmd = Command::parse(&["seal".to_owned(), "-".to_owned()], toy.root()).unwrap();
        assert_eq!(cmd.run(&mut inp, &mut out, &mut err).unwrap(), 0);
        String::from_utf8(out).unwrap()
    };
    for (from, to, needle) in [
        (
            "Crate: `counter_core`",
            "Crate: `other_core`",
            "Crate differs",
        ),
        (
            "Instance: `mkConstants 2 2`",
            "Instance: `mkConstants 9 9`",
            "Instance differs",
        ),
        ("StatesKept: `3`", "StatesKept: `bad`", "invalid StatesKept"),
        (
            "FullIsFull: `covered by FullIsFull_covered`",
            "FullIsFull: `covered by Other_covered`",
            "disagrees with core.txt",
        ),
        (
            "FullIsFull: `covered by FullIsFull_covered`",
            "FullIsFull: `not covered`",
            "declared `covered`",
        ),
        ("StatesKept: `3`", "StatesKept: ``", "invalid Result line"),
        (
            "StatesKept: `3`",
            "StatesKept: `3`4`",
            "invalid Result line",
        ),
    ] {
        let tampered = reseal(&format!("{}\n", body.replace(from, to)));
        let _p = toy.put("examples/demo/rocq/cluster.receipt.md", &tampered);
        let cmp = receipt.compare().unwrap();
        assert_eq!(cmp.status(), Status::Stale, "{from} -> {to}");
        assert!(
            cmp.problems().iter().any(|p| p.contains(needle)),
            "missing `{needle}` in {:?}",
            cmp.problems()
        );
    }
}
