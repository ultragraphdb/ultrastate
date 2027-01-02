// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::path::{Path, PathBuf};
use std::process::Command;

use ultrastate_rust::{
    emit_check_rs, emit_rust_crate, plan_arm_cases, rocq_arm_reads, verify_reads, CoreDomains,
    CoreList, CoreShape, ManifestMode, RocqReader, RocqTool, CHUNK_SIZE, DEFAULT_ARM_BUDGET,
};

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .to_path_buf()
}

#[test]
fn test_lease_plans_cover1_cover2_chunking_and_budget_refusal() {
    if !crate::utils_tests::has_rocq("test_lease_plans_cover1_cover2_chunking_and_budget_refusal") {
        return;
    }
    let folder = repo_root().join("conformance/fixtures/rocq/lease/rocq");
    let core = CoreList::parse("crate lease_core\ninstance mkConstants 2 10 3 100\n").unwrap();
    let tool = RocqTool::find(&folder, None, None).unwrap();
    let spec = RocqReader::new(tool).read_spec(&folder, &core).unwrap();
    let shape = CoreShape::validate(&spec).unwrap();
    let domains = CoreDomains::analyze(&spec, &shape, &core).unwrap();
    let reads = rocq_arm_reads(&spec, &shape).unwrap();
    let plans = plan_arm_cases(&shape, &domains, &reads, DEFAULT_ARM_BUDGET).unwrap();

    let tick = plans.iter().find(|p| p.arm() == "Tick").unwrap();
    assert!(tick.is_cover2());
    assert_eq!(tick.total_cases(), 20_402);

    let acq = plans.iter().find(|p| p.arm() == "Acquire").unwrap();
    assert!(!acq.is_cover2());
    assert_eq!(acq.total_cases(), 67_266);

    let rel = plans.iter().find(|p| p.arm() == "Release").unwrap();
    assert!(rel.is_cover2());
    assert_eq!(rel.total_cases(), 12);

    let err = plan_arm_cases(&shape, &domains, &reads, 1_000).unwrap_err();
    assert!(err.to_string().contains("exceeds budget"), "{err}");
}

#[test]
fn test_lease_check_binary_emits_chunked_v_files() {
    if !crate::utils_tests::has_rocq("test_lease_check_binary_emits_chunked_v_files") {
        return;
    }
    let folder = repo_root().join("conformance/fixtures/rocq/lease/rocq");
    let core = CoreList::parse("crate lease_core\ninstance mkConstants 2 10 3 100\n").unwrap();
    let tool = RocqTool::find(&folder, None, None).unwrap();
    let spec = RocqReader::new(tool).read_spec(&folder, &core).unwrap();
    let shape = CoreShape::validate(&spec).unwrap();
    let domains = CoreDomains::analyze(&spec, &shape, &core).unwrap();
    let reads = rocq_arm_reads(&spec, &shape).unwrap();
    let mut emitted =
        emit_rust_crate(&spec, &shape, &domains, &core, ManifestMode::Standalone).unwrap();
    verify_reads(&emitted, &domains, &reads).unwrap();
    let (check_rs, _plans) = emit_check_rs(
        core.crate_name(),
        &spec,
        &shape,
        &domains,
        &reads,
        DEFAULT_ARM_BUDGET,
    )
    .unwrap();
    emitted.insert_file("src/bin/check.rs".to_owned(), check_rs);

    let base = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("ultrastate_rust_check_emit_lease");
    let _gone = std::fs::remove_dir_all(&base);
    let crate_dir = base.join("crate");
    let cases_dir = base.join("cases");
    for (path, text) in emitted.files() {
        let full = crate_dir.join(path);
        std::fs::create_dir_all(full.parent().unwrap()).unwrap();
        std::fs::write(full, text).unwrap();
    }
    let out = Command::new("cargo")
        .args([
            "run",
            "--offline",
            "--manifest-path",
            crate_dir.join("Cargo.toml").to_str().unwrap(),
            "--bin",
            "check",
            "--",
            cases_dir.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "check.rs failed:\n{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let tick_v = std::fs::read_to_string(cases_dir.join("Cases_Tick.v")).unwrap();
    assert!(tick_v.contains("From Proof Require Import Cases_Tick_1"));
    assert!(tick_v.contains("Cases_Tick_1.cases_Tick_1 ++"));
    assert!(std::fs::read_to_string(cases_dir.join("Cases_Tick_1.v"))
        .unwrap()
        .contains("Definition cases_Tick_1"));
    assert!(std::fs::read_to_string(cases_dir.join("Cases_Tick_5.v"))
        .unwrap()
        .contains("Definition cases_Tick_5"));
    assert!(std::fs::read_to_string(cases_dir.join("Lib.v"))
        .unwrap()
        .contains("Z.modulo"));
    assert!(std::fs::read_to_string(cases_dir.join("Init.v"))
        .unwrap()
        .contains("InitNode"));
    assert_eq!(CHUNK_SIZE, 4_096);
}

#[test]
fn test_paxos_single_opt_record_budget_and_ordering() {
    if !crate::utils_tests::has_rocq("test_paxos_single_opt_record_budget_and_ordering") {
        return;
    }
    let folder = repo_root().join("examples/paxos/paxos_single/rocq");
    let core =
        CoreList::parse("crate paxos_single_core\ninstance mkConstants 3 1 1 false\n").unwrap();
    let tool = RocqTool::find(&folder, None, None).unwrap();
    let spec = RocqReader::new(tool).read_spec(&folder, &core).unwrap();
    let shape = CoreShape::validate(&spec).unwrap();
    let domains = CoreDomains::analyze(&spec, &shape, &core).unwrap();
    let reads = rocq_arm_reads(&spec, &shape).unwrap();
    let plans = plan_arm_cases(&shape, &domains, &reads, DEFAULT_ARM_BUDGET).unwrap();
    let start_polling = plans.iter().find(|p| p.arm() == "StartPolling").unwrap();
    assert_eq!(start_polling.total_cases(), 96_000);
    let (check_rs, _) = emit_check_rs(
        core.crate_name(),
        &spec,
        &shape,
        &domains,
        &reads,
        DEFAULT_ARM_BUDGET,
    )
    .unwrap();
    // `IntRange` extra sentinel `-1` precedes `0..=1`, and `Set` reverses bit order (`w - 1 - i`).
    assert!(check_rs.contains("[-1_i8, 0_i8, 1_i8]"));
    assert!(check_rs.contains("3 - 1 - i"));
    // `VoteSlot` (`OptRecord`) emits absent constant first, before looping over present slots.
    assert!(check_rs.contains("VoteSlot::try_new(false, -1, -1)"));
}
