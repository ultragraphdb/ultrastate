// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use ultrastate_receipts::{ClusterReceipt, PropertyStatus, Status};

use crate::utils_tests::toy_cluster_gate::{
    ToyClusterGate, DEFAULT_STATES_1_V, DEFAULT_STATES_TXT, DEFAULT_SWEEP_TXT,
};

const COVERING_CORE: &str =
    "crate counter_core\ncluster CounterCluster\nset full\nsearch covering\ncovered FullIsFull\nstill proved\ninstance mkConstants 2 2\n";
const FULL_CORE: &str =
    "crate counter_core\ncluster CounterCluster\nset full\nsearch full\ninstance mkConstants 2 2\n";

#[test]
fn states_gate_stages_without_mutating_source_or_files() {
    let toy = ToyClusterGate::new(COVERING_CORE);
    let (proved, log) = toy.verify_states();
    assert!(proved.is_proved(), "{log}");
    assert_eq!(proved.states_kept(), 3);
    assert_eq!(proved.state_files(), 1);
    assert_eq!(proved.successors(), 5);
    assert!(!proved.sweep().contains(", sec="));

    assert!(!toy.example().join("out/counter_core/Cargo.lock").exists());
    assert!(!toy.files().join("states/Start.v").exists());
    assert!(!toy.files().join("states/States_1.v").exists());
    assert!(toy.read("fake/cargo.log").contains("--features explore"));
    let staged_toml = toy.read("fake/staged_manifest.toml");
    assert!(
        staged_toml.contains(
            &toy.root()
                .join("crates/ultrastate_sweep")
                .display()
                .to_string()
        ),
        "{staged_toml}"
    );
    let text_probe = toy.probe("states", "Text");
    for needle in [
        "From Proof Require Text.",
        "Proof.Exec.FullIsFullX",
        "Proof.Exec.HeardOfFullX",
        "proved_agree_means",
        "proved_state_rel",
        "proved_state_same",
    ] {
        assert!(
            text_probe.contains(needle),
            "missing `{needle}` in:\n{text_probe}"
        );
    }
    assert!(
        !text_probe.contains("Require Import Spec Exec Text"),
        "{text_probe}"
    );
    let start_probe = toy.probe("states", "Start");
    assert!(start_probe.contains("From Proof Require Text Start."));
    assert!(
        start_probe.contains("Proof.Start.init_agrees"),
        "{start_probe}"
    );
    let s1_probe = toy.probe("states", "States_1");
    assert!(s1_probe.contains("From Proof Require Text States_1."));
    assert!(
        s1_probe.contains("UltraCluster.Compare.Agree 3 5"),
        "{s1_probe}"
    );
}

#[test]
fn states_gate_supports_workspace_rewrite_explorer_and_prewritten_fixture() {
    let toy = ToyClusterGate::new(COVERING_CORE);
    let _ws_toml = toy.put(
        "examples/demo/out/counter_core/Cargo.toml",
        "[package]\nname = \"counter_core\"\nedition.workspace = true\nrust-version.workspace = true\nversion.workspace = true\nlicense.workspace = true\n\n\
         [features]\nexplore = [\"dep:ultrastate_sweep\"]\n\n\
         [dependencies]\nultrastate_sweep = { workspace = true, optional = true }\n\n\
         [lints]\nworkspace = true\n",
    );
    let _root_toml = toy.put(
        "Cargo.toml",
        "[workspace]\nmembers = []\n[workspace.package]\nedition = \"2021\"\nrust-version = \"1.90\"\nversion = \"0.1.0\"\nlicense = \"Apache-2.0\"\n",
    );
    toy.reseal_siblings();
    let (proved, log) = toy.verify_states();
    assert!(proved.is_proved(), "{log}");
    let staged = toy.read("fake/staged_manifest.toml");
    assert!(staged.starts_with("[workspace]\n"), "{staged}");
    assert!(staged.contains("[workspace.package]"), "{staged}");
    assert!(staged.contains("[workspace.dependencies]"), "{staged}");
    assert!(staged.contains("edition = \"2021\""), "{staged}");
    assert!(staged.contains("version = \"0.1.0\""), "{staged}");
    assert!(staged.contains("version.workspace = true"), "{staged}");
    assert!(staged.contains("crates/ultrastate_sweep"), "{staged}");
    assert!(!staged.contains("[lints]"), "{staged}");

    let _spaced = toy.put(
        "examples/demo/out/counter_core/Cargo.toml",
        "[workspace]\n\n[package]\nname = \"counter_core\"\nedition = \"2021\"\nversion = \"0.1.0\"\n\n\
         [features]\nexplore = [\"dep:ultrastate_sweep\"]\n\n\
         [dependencies]\nultrastate_sweep = { path =  '../../../../crates/ultrastate_sweep', optional = true }\n",
    );
    toy.reseal_siblings();
    let (proved_sp, log_sp) = toy.verify_states();
    assert!(proved_sp.is_proved(), "{log_sp}");
    let staged_sp = toy.read("fake/staged_manifest.toml");
    assert!(
        staged_sp.contains(
            &toy.root()
                .join("crates/ultrastate_sweep")
                .display()
                .to_string()
        ),
        "{staged_sp}"
    );
}

#[test]
fn states_gate_supports_explorer_and_prewritten_overlay_fixture() {
    let toy = ToyClusterGate::new(COVERING_CORE);
    let mut out = Vec::new();
    let exp = toy
        .gate()
        .with_explorer(toy.fake_explorer())
        .verify_states(toy.example(), &mut out)
        .unwrap();
    assert!(exp.is_proved(), "{}", String::from_utf8_lossy(&out));
    assert!(toy.read("fake/explorer.log").contains("states"));

    let _fx = toy.put("fx/fixture.txt", "spec examples/demo/rocq\n");
    let _fc = toy.put("fx/core.txt", COVERING_CORE);
    let _ft = toy.put("fx/states/Text.v", "(* text *)\n");
    let _fs = toy.put("fx/states/Start.v", "(* start *)\n");
    let _f1 = toy.put("fx/states/States_1.v", DEFAULT_STATES_1_V);
    let _fm = toy.put("fx/states/states.txt", DEFAULT_STATES_TXT);
    let _fw = toy.put("fx/states/sweep.txt", DEFAULT_SWEEP_TXT);
    let _rm = std::fs::remove_file(toy.root().join("fake/cargo.log"));
    let _rm_list = std::fs::remove_file(toy.root().join(ultrastate_receipts::CLUSTER));
    let mut fx_out = Vec::new();
    let fx_res = toy
        .gate()
        .verify_states(&toy.root().join("fx"), &mut fx_out)
        .unwrap();
    assert!(fx_res.is_proved(), "{}", String::from_utf8_lossy(&fx_out));
    assert!(!toy.root().join("fake/cargo.log").exists());

    let _ov_meta = toy.put("fx_ov/fixture.txt", "base fx\n");
    let _ov_s1 = toy.put(
        "fx_ov/states/States_1.v",
        "(* overlay *)\nLemma states_agree : compare' cases' = Agree 3 5.\nProof. computed_once. Qed.\n",
    );
    let mut ov_out = Vec::new();
    let ov_res = toy
        .gate()
        .verify_states(&toy.root().join("fx_ov"), &mut ov_out)
        .unwrap();
    assert!(ov_res.is_proved(), "{}", String::from_utf8_lossy(&ov_out));
}

#[test]
fn states_gate_refuses_pre_rocq_errors_and_bad_manifest() {
    for (rel, body, needle) in [
        (
            "fake/states.txt",
            "search covering\nstates 3\nfiles 1\nper_file 5000\nsteps 5\nviolated FullIsFull\n",
            "violated",
        ),
        (
            "fake/sweep.txt",
            "kept=99, visited=99, sec=0\n",
            "sweep.txt count",
        ),
        (
            "fake/states.txt",
            "search covering\nstates 3\nfiles 2\nper_file 2\nsteps 5\n",
            "missing `States_2.v`",
        ),
        (
            "fake/States_1.v",
            "Definition cases' : list Cases' := nil.\nLemma states_agree : compare' cases' = Agree 99 5.\nProof. computed_once. Qed.\n",
            "summed States_*.v counts",
        ),
        (
            "fake/states.txt",
            "search covering\nstates 3\nfiles 1\nper_file 5000\nsteps 5\ncovered FullIsFull FullIsFull_covered\ncovered FullIsFull FullIsFull_covered\n",
            "twice",
        ),
        (
            "fake/states.txt",
            "search covering\nstates 0\nfiles 1\nper_file 5000\nsteps 0\n",
            "at least 1",
        ),
        (
            "fake/states.txt",
            "search covering\nstates 3\nfiles 1\nper_file 0\nsteps 5\n",
            "at least 1",
        ),
        (
            "fake/sweep.txt",
            "kept=3, visited=4, sec=0, symmetry=yes\nviolated: FullIsFull\n",
            "sweep.txt reports violated",
        ),
    ] {
        let toy = ToyClusterGate::new(COVERING_CORE);
        let _p = toy.put(rel, body);
        let (proved, log) = toy.verify_states();
        assert!(!proved.is_proved(), "{needle}: {log}");
        assert!(log.contains(needle), "expected `{needle}` in:\n{log}");
    }
}

#[test]
fn states_gate_strips_sec_and_refuses_subdir_or_missing_explore() {
    let toy_dir = ToyClusterGate::new(COVERING_CORE);
    let _p = toy_dir.put("fx_dir/fixture.txt", "spec examples/demo/rocq\n");
    let _fc = toy_dir.put("fx_dir/core.txt", COVERING_CORE);
    let _ft = toy_dir.put("fx_dir/states/Text.v", "(* text *)\n");
    let _fs = toy_dir.put("fx_dir/states/Start.v", "(* start *)\n");
    let _f1 = toy_dir.put("fx_dir/states/States_1.v", DEFAULT_STATES_1_V);
    let _fm = toy_dir.put("fx_dir/states/states.txt", DEFAULT_STATES_TXT);
    let _fw = toy_dir.put("fx_dir/states/sweep.txt", "kept=3, sec=0, symmetry=yes\n");
    let mut ok_out = Vec::new();
    let ok_res = toy_dir
        .gate()
        .verify_states(&toy_dir.root().join("fx_dir"), &mut ok_out)
        .unwrap();
    assert!(ok_res.is_proved(), "{}", String::from_utf8_lossy(&ok_out));
    assert_eq!(ok_res.sweep(), "kept=3, symmetry=yes");
    let _sub = toy_dir.put("fx_dir/states/extra/Bad.v", "(* bad *)\n");
    let mut bad_out = Vec::new();
    let bad_res = toy_dir
        .gate()
        .verify_states(&toy_dir.root().join("fx_dir"), &mut bad_out)
        .unwrap();
    assert!(!bad_res.is_proved());
    assert!(String::from_utf8_lossy(&bad_out).contains("unexpected subdirectory"));

    let toy = ToyClusterGate::new(COVERING_CORE);
    let _no_feat = toy.put(
        "examples/demo/out/counter_core/Cargo.toml",
        "[workspace]\n[package]\nname = \"counter_core\"\nedition = \"2021\"\nversion = \"0.1.0\"\n",
    );
    toy.reseal_siblings();
    let (proved, log) = toy.verify_states();
    assert!(!proved.is_proved(), "{log}");
    assert!(log.contains("explore"), "{log}");
}

#[test]
fn cluster_gate_seals_covering_and_full_and_skips_when_current() {
    let toy = ToyClusterGate::new(COVERING_CORE);
    let (proved, log) = toy.verify_cluster();
    assert!(proved.is_proved() && !proved.is_skipped(), "{log}");
    assert_eq!(
        proved.properties(),
        &[
            (
                "FullIsFull".to_owned(),
                PropertyStatus::CoveredBy("FullIsFull_covered".to_owned())
            ),
            ("HeardOfFull".to_owned(), PropertyStatus::NotCovered),
        ]
    );
    let receipt = ClusterReceipt::new(toy.example(), toy.root(), None);
    assert_eq!(receipt.compare().unwrap().status(), Status::Current);

    let _rm1 = std::fs::remove_file(toy.root().join("fake/rocq.log"));
    let _rm2 = std::fs::remove_file(toy.root().join("fake/cargo.log"));
    let (skipped, skip_log) = toy.verify_cluster();
    assert!(skipped.is_skipped(), "{skip_log}");
    assert!(!toy.root().join("fake/rocq.log").exists());
    assert!(!toy.root().join("fake/cargo.log").exists());

    let toy_full = ToyClusterGate::new(FULL_CORE);
    let _s = toy_full.put(
        "fake/states.txt",
        "search full\nstates 3\nfiles 1\nper_file 5000\nsteps 5\n",
    );
    let _w = toy_full.put("fake/sweep.txt", "states=3, events=5, steps=5, depth=2\n");
    let _pc = toy_full.put(
        "fake/print_cluster.out",
        &toy_full
            .read("fake/print_cluster.out")
            .replace("Definition HeardOfFullX", "Definition IgnoredX"),
    );
    let (full_proved, full_log) = toy_full.verify_cluster();
    assert!(full_proved.is_proved(), "{full_log}");
    assert_eq!(
        full_proved.properties(),
        &[
            ("FullIsFull".to_owned(), PropertyStatus::Explored),
            ("HeardOfFull".to_owned(), PropertyStatus::NotExplored),
        ]
    );
}

#[test]
fn cluster_gate_refuses_explorer_stale_core_and_bad_crosscheck() {
    let toy = ToyClusterGate::new(COVERING_CORE);
    let mut out = Vec::new();
    let err = toy
        .gate()
        .with_explorer(toy.fake_explorer())
        .verify_cluster(toy.example(), &mut out)
        .unwrap_err();
    assert!(
        err.to_string().contains("does not take --explorer"),
        "{err}"
    );

    std::fs::remove_file(toy.example().join("rocq/core.receipt.md")).unwrap();
    let err2 = toy
        .gate()
        .verify_cluster(toy.example(), &mut out)
        .unwrap_err();
    assert!(err2.to_string().contains("core.receipt.md"), "{err2}");

    let toy2 = ToyClusterGate::new(COVERING_CORE);
    let _bad = toy2.put(
        "fake/states.txt",
        "search covering\nstates 3\nfiles 1\nper_file 5000\nsteps 5\nconditions Next_covers\ncovered HeardOfFull HeardOfFull_covered\n",
    );
    let (p2, log2) = toy2.verify_cluster();
    assert!(!p2.is_proved(), "{log2}");
    assert!(p2.outcomes().contains_key("crosscheck"), "{log2}");
    assert!(!toy2.example().join("rocq/cluster.receipt.md").exists());

    let toy3 = ToyClusterGate::new(COVERING_CORE);
    let _no_exp = toy3.put(
        "fake/print_cluster.out",
        &toy3
            .read("fake/print_cluster.out")
            .replace("Parameter FullIsFull_explored : Prop.", ""),
    );
    let (p3, log3) = toy3.verify_cluster();
    assert!(!p3.is_proved(), "{log3}");
    assert!(log3.contains("FullIsFull_explored"), "{log3}");
    assert!(!toy3.example().join("rocq/cluster.receipt.md").exists());
}
