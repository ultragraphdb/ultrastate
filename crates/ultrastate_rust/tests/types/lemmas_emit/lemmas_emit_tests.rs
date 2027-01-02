// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;

use ultrastate_rust::{
    check_lemmas_on_disk, emit_check_rs, emit_lemmas, emit_rust_crate, rocq_arm_reads,
    verify_reads, write_lemmas_to_dir, CoreDomains, CoreList, CoreShape, ManifestMode, RocqReader,
    RocqTool, DEFAULT_ARM_BUDGET,
};

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .to_path_buf()
}

fn rocq_compile(
    rocq_bin: &str,
    lib_dir: &Path,
    step_dir: &Path,
    proof_dir: Option<&Path>,
    file: &Path,
) {
    let mut cmd = Command::new(rocq_bin);
    let _cmd = cmd
        .current_dir(file.parent().unwrap())
        .env_remove("ROCQPATH")
        .env_remove("COQPATH")
        .args([
            "compile",
            "-Q",
            lib_dir.to_str().unwrap(),
            "UltraState",
            "-Q",
            step_dir.to_str().unwrap(),
            "UltraStep",
        ]);
    if let Some(p) = proof_dir {
        let _p = cmd.args(["-Q", p.to_str().unwrap(), "Proof"]);
    }
    let out = cmd.arg(file.to_str().unwrap()).output().unwrap();
    assert!(
        out.status.success(),
        "rocq compile failed on {}:\nstdout: {}\nstderr: {}",
        file.display(),
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
}

fn compile_shared_libs(rocq_bin: &str, work: &Path) -> (PathBuf, PathBuf) {
    let lib_dir = work.join("lib");
    let step_dir = work.join("step");
    std::fs::create_dir_all(&lib_dir).unwrap();
    std::fs::create_dir_all(&step_dir).unwrap();
    let root = repo_root();
    let lib_order = [
        "Ranges.v",
        "Majority.v",
        "Tactic.v",
        "Update.v",
        "Finite.v",
        "Sequences.v",
        "Tables.v",
        "Cluster.v",
    ];
    for f in lib_order {
        let dst = lib_dir.join(f);
        let _b = std::fs::copy(root.join("rocq/lib").join(f), &dst).unwrap();
        rocq_compile(rocq_bin, &lib_dir, &step_dir, None, &dst);
    }
    for f in ["Step.v", "Cover.v"] {
        let dst = step_dir.join(f);
        let _b = std::fs::copy(root.join("rocq/step").join(f), &dst).unwrap();
        rocq_compile(rocq_bin, &lib_dir, &step_dir, None, &dst);
    }
    (lib_dir, step_dir)
}

fn build_and_compile_fixture(
    tag: &str,
    spec_rel: &str,
    core_txt: &str,
    compile_cases: bool,
) -> PathBuf {
    let base = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join("ultrastate_rust_lemmas_emit")
        .join(tag);
    let _gone = std::fs::remove_dir_all(&base);
    let (lib_dir, step_dir) = compile_shared_libs("rocq", &base);
    let proof_dir = base.join("proof");
    let crate_dir = base.join("crate");
    std::fs::create_dir_all(&proof_dir).unwrap();
    let arms = generate_fixture_files(&base, &proof_dir, &crate_dir, spec_rel, core_txt);
    run_check_binary(tag, &crate_dir, &proof_dir);
    compile_fixture_rocq(&lib_dir, &step_dir, &proof_dir, &arms, compile_cases);
    base
}

fn generate_fixture_files(
    base: &Path,
    proof_dir: &Path,
    crate_dir: &Path,
    spec_rel: &str,
    core_txt: &str,
) -> Vec<String> {
    let spec_src = repo_root().join(spec_rel);
    let rocq_folder = spec_src.parent().unwrap();
    let _b = std::fs::copy(&spec_src, proof_dir.join("Spec.v")).unwrap();
    let core = CoreList::parse(core_txt).unwrap();
    let tool = RocqTool::find(&repo_root(), None, None).unwrap();
    let folder = if rocq_folder.ends_with("out") {
        rocq_folder.parent().unwrap()
    } else {
        rocq_folder
    };
    let spec = RocqReader::new(tool).read_spec(folder, &core).unwrap();
    let shape = CoreShape::validate(&spec).unwrap();
    let domains = CoreDomains::analyze(&spec, &shape, &core).unwrap();
    let reads = rocq_arm_reads(&spec, &shape).unwrap();
    let mut emitted =
        emit_rust_crate(&spec, &shape, &domains, &core, ManifestMode::Standalone).unwrap();
    verify_reads(&emitted, &domains, &reads).unwrap();
    let (check_rs, plans) = emit_check_rs(
        core.crate_name(),
        &spec,
        &shape,
        &domains,
        &reads,
        DEFAULT_ARM_BUDGET,
    )
    .unwrap();
    emitted.insert_file("src/bin/check.rs".to_owned(), check_rs);
    for (rel, text) in emitted.files() {
        let full = crate_dir.join(rel);
        std::fs::create_dir_all(full.parent().unwrap()).unwrap();
        std::fs::write(full, text).unwrap();
    }
    let lemmas = emit_lemmas(&spec, &shape, &domains, &reads, &plans).unwrap();
    write_lemmas_to_dir(base, &lemmas).unwrap();
    for (name, text) in &lemmas {
        std::fs::write(proof_dir.join(name), text).unwrap();
    }
    plans.iter().map(|p| p.arm().to_owned()).collect()
}

fn run_check_binary(tag: &str, crate_dir: &Path, proof_dir: &Path) {
    let run = Command::new("cargo")
        .args([
            "run",
            "--offline",
            "--manifest-path",
            crate_dir.join("Cargo.toml").to_str().unwrap(),
            "--bin",
            "check",
            "--",
            proof_dir.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert!(
        run.status.success(),
        "{tag} check.rs failed:\n{}",
        String::from_utf8_lossy(&run.stderr)
    );
}

fn compile_fixture_rocq(
    lib_dir: &Path,
    step_dir: &Path,
    proof_dir: &Path,
    arms: &[String],
    compile_cases: bool,
) {
    for f in [
        "Spec.v",
        "Names.v",
        "Lib.v",
        "Init.v",
        "Domain_read.v",
        "Step_index.v",
        "Step_closed.v",
    ] {
        rocq_compile(
            "rocq",
            lib_dir,
            step_dir,
            Some(proof_dir),
            &proof_dir.join(f),
        );
    }
    for arm in arms {
        rocq_compile(
            "rocq",
            lib_dir,
            step_dir,
            Some(proof_dir),
            &proof_dir.join(format!("Step_reads_{arm}.v")),
        );
        if compile_cases {
            let prefix = format!("Cases_{arm}_");
            let mut shards: Vec<String> = std::fs::read_dir(proof_dir)
                .unwrap()
                .filter_map(Result::ok)
                .map(|e| e.file_name().to_string_lossy().into_owned())
                .filter(|n| n.starts_with(&prefix) && n.ends_with(".v"))
                .collect();
            shards.sort_by_key(|n| {
                n.strip_prefix(&prefix)
                    .and_then(|s| s.strip_suffix(".v"))
                    .and_then(|s| s.parse::<usize>().ok())
                    .unwrap_or(0)
            });
            for shard in shards {
                rocq_compile(
                    "rocq",
                    lib_dir,
                    step_dir,
                    Some(proof_dir),
                    &proof_dir.join(shard),
                );
            }
            rocq_compile(
                "rocq",
                lib_dir,
                step_dir,
                Some(proof_dir),
                &proof_dir.join(format!("Cases_{arm}.v")),
            );
            rocq_compile(
                "rocq",
                lib_dir,
                step_dir,
                Some(proof_dir),
                &proof_dir.join(format!("Cover_{arm}.v")),
            );
        }
    }
}

#[test]
fn test_lease_lemmas_and_cases_compile_in_rocq() {
    if !crate::utils_tests::has_rocq("test_lease_lemmas_and_cases_compile_in_rocq") {
        return;
    }
    let _dir = build_and_compile_fixture(
        "lease",
        "conformance/fixtures/rocq/lease/rocq/Spec.v",
        "crate lease_core\ninstance mkConstants 2 2 1 4\n",
        true,
    );
}

#[test]
fn test_timers_lemmas_and_cases_compile_in_rocq() {
    if !crate::utils_tests::has_rocq("test_timers_lemmas_and_cases_compile_in_rocq") {
        return;
    }
    let _t = build_and_compile_fixture(
        "timers",
        "conformance/fixtures/rocq/timers/rocq/out/Spec.v",
        "crate timers_core\ninstance mkConstants 2 1\n",
        true,
    );
}

#[test]
fn test_counter_lemmas_and_cases_compile_in_rocq() {
    if !crate::utils_tests::has_rocq("test_counter_lemmas_and_cases_compile_in_rocq") {
        return;
    }
    let _c = build_and_compile_fixture(
        "counter",
        "conformance/fixtures/rocq/counter/rocq/out/Spec.v",
        "crate counter_core\ninstance mkConstants 3 2\n",
        true,
    );
}

#[test]
fn test_paxos_single_lemmas_compile_in_rocq() {
    if !crate::utils_tests::has_rocq("test_paxos_single_lemmas_compile_in_rocq") {
        return;
    }
    let _p = build_and_compile_fixture(
        "paxos_single",
        "examples/paxos/paxos_single/rocq/out/Spec.v",
        "crate paxos_single_core\ninstance mkConstants 3 1 1 false\n",
        true,
    );
}

#[test]
fn test_check_lemmas_on_disk_detects_missing_modified_and_stale() {
    let base = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("ultrastate_rust_check_lemmas");
    let _gone = std::fs::remove_dir_all(&base);
    let mut lemmas = BTreeMap::new();
    let _a = lemmas.insert("Names.v".to_owned(), "(* names *)\n".to_owned());
    let _b = lemmas.insert("Step_closed.v".to_owned(), "(* closed *)\n".to_owned());
    write_lemmas_to_dir(&base, &lemmas).unwrap();
    check_lemmas_on_disk(&base, &lemmas).unwrap();

    // Missing file.
    std::fs::remove_file(base.join("lemmas/Step_closed.v")).unwrap();
    let err_missing = check_lemmas_on_disk(&base, &lemmas).unwrap_err();
    assert!(err_missing.to_string().contains("missing"));

    // Modified file.
    std::fs::write(base.join("lemmas/Step_closed.v"), "(* altered *)\n").unwrap();
    let err_diff = check_lemmas_on_disk(&base, &lemmas).unwrap_err();
    assert!(err_diff.to_string().contains("differs"));

    // Restored, plus stale extra .v file.
    write_lemmas_to_dir(&base, &lemmas).unwrap();
    std::fs::write(base.join("lemmas/Old_arm.v"), "(* stale *)\n").unwrap();
    let err_stale = check_lemmas_on_disk(&base, &lemmas).unwrap_err();
    assert!(err_stale.to_string().contains("stale"));
}

#[test]
fn test_cli_files_emits_lemmas_and_preserves_hand_proofs() {
    if !crate::utils_tests::has_rocq("test_cli_files_emits_lemmas_and_preserves_hand_proofs") {
        return;
    }
    let base = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("ultrastate_rust_hand_preserve");
    let _gone = std::fs::remove_dir_all(&base);
    let rocq_dir = base.join("rocq");
    let hand_dir = rocq_dir.join("core/hand");
    let files_dir = base.join("files");
    std::fs::create_dir_all(&hand_dir).unwrap();
    let _b = std::fs::copy(
        repo_root().join("conformance/fixtures/rocq/lease/rocq/Spec.v"),
        rocq_dir.join("Spec.v"),
    )
    .unwrap();
    std::fs::write(
        rocq_dir.join("core.txt"),
        "crate lease_core\ninstance mkConstants 2 10 3 100\n",
    )
    .unwrap();
    let hand_text = "(* custom hand proof *)\nLemma Step_closed : True. Proof. exact I. Qed.\n";
    let hand_file = hand_dir.join("Step_closed.v");
    std::fs::write(&hand_file, hand_text).unwrap();

    let bin = env!("CARGO_BIN_EXE_rust_gen");
    let out = Command::new(bin)
        .args([
            "--manifest=standalone",
            &format!("--files={}", files_dir.display()),
            "--root",
            repo_root().to_str().unwrap(),
            rocq_dir.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "rust_gen --files failed:\n{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(files_dir.join("lemmas/Names.v").exists());
    assert!(files_dir.join("lemmas/Step_closed.v").exists());
    assert!(files_dir.join("lemmas/Cover_Tick.v").exists());
    assert_eq!(std::fs::read_to_string(&hand_file).unwrap(), hand_text);
}
