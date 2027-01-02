// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::path::{Path, PathBuf};
use std::process::Command;

use ultrastate_rust::{
    emit_cluster_check_bin, emit_rust_crate_with_sweep, emit_text_v, rocq_arm_reads, verify_reads,
    write_text_to_dir, ClusterSchema, CoreDomains, CoreList, CoreShape, ManifestMode, RocqReader,
    RocqTool, SweepDep, DEFAULT_ARM_BUDGET,
};

pub(super) fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .to_path_buf()
}

pub(super) fn rocq_compile(
    lib_dir: &Path,
    step_dir: &Path,
    cluster_dir: &Path,
    proof_dir: &Path,
    file: &Path,
) -> String {
    let out = Command::new("rocq")
        .current_dir(proof_dir)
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
            "-Q",
            cluster_dir.to_str().unwrap(),
            "UltraCluster",
            "-Q",
            proof_dir.to_str().unwrap(),
            "Proof",
            file.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
    let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
    assert!(
        out.status.success(),
        "rocq compile failed on {}:\nstdout: {stdout}\nstderr: {stderr}",
        file.display()
    );
    stdout
}

pub(super) fn compile_shared(work: &Path) -> (PathBuf, PathBuf, PathBuf) {
    let root = repo_root();
    let lib_dir = work.join("lib");
    let step_dir = work.join("step");
    let cluster_dir = work.join("cluster");
    let empty_proof = work.join("proof");
    for d in [&lib_dir, &step_dir, &cluster_dir, &empty_proof] {
        std::fs::create_dir_all(d).unwrap();
    }
    for name in [
        "Ranges.v",
        "Majority.v",
        "Update.v",
        "Tactic.v",
        "Finite.v",
        "Sequences.v",
        "Tables.v",
        "Cluster.v",
    ] {
        let _n = std::fs::copy(root.join("rocq/lib").join(name), lib_dir.join(name)).unwrap();
        let _s = rocq_compile(
            &lib_dir,
            &step_dir,
            &cluster_dir,
            &empty_proof,
            &lib_dir.join(name),
        );
    }
    for name in ["Step.v", "Cover.v"] {
        let _n = std::fs::copy(root.join("rocq/step").join(name), step_dir.join(name)).unwrap();
        let _s = rocq_compile(
            &lib_dir,
            &step_dir,
            &cluster_dir,
            &empty_proof,
            &step_dir.join(name),
        );
    }
    for name in ["Equal.v", "Covering.v", "Written.v", "Compare.v"] {
        let _n =
            std::fs::copy(root.join("rocq/cluster").join(name), cluster_dir.join(name)).unwrap();
        let _s = rocq_compile(
            &lib_dir,
            &step_dir,
            &cluster_dir,
            &empty_proof,
            &cluster_dir.join(name),
        );
    }
    (lib_dir, step_dir, cluster_dir)
}

pub(super) fn write_emitted_crate(
    out_dir: &Path,
    files: &std::collections::BTreeMap<String, String>,
) {
    for (rel, text) in files {
        let path = out_dir.join(rel);
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).unwrap();
        }
        std::fs::write(&path, text).unwrap();
    }
}

pub(super) fn emit_cluster_to_dir(
    rocq_dir: &Path,
    core_txt: &str,
    crate_dir: &Path,
    sweep_dep: &SweepDep,
) -> (ultrastate_rust::EmittedCrate, String) {
    let core_list = CoreList::parse(core_txt).unwrap();
    let tool = RocqTool::find(rocq_dir, None, None).unwrap();
    let (spec, cluster) = RocqReader::new(tool)
        .read_with_cluster(rocq_dir, &core_list)
        .unwrap();
    let cluster = cluster.unwrap();
    let shape = CoreShape::validate(&spec).unwrap();
    let domains = CoreDomains::analyze(&spec, &shape, &core_list).unwrap();
    let expected_reads = rocq_arm_reads(&spec, &shape).unwrap();
    let schema = ClusterSchema::analyze(&spec, &cluster, &shape, &domains, &core_list).unwrap();
    let mut emitted = emit_rust_crate_with_sweep(
        &spec,
        &shape,
        &domains,
        &core_list,
        ManifestMode::Standalone,
        sweep_dep,
    )
    .unwrap();
    verify_reads(&emitted, &domains, &expected_reads).unwrap();
    let (bin_files, _) = emit_cluster_check_bin(
        core_list.crate_name(),
        &spec,
        &cluster,
        &shape,
        &domains,
        &schema,
        &core_list,
        &expected_reads,
        DEFAULT_ARM_BUDGET,
    )
    .unwrap();
    for (rel, text) in bin_files {
        emitted.insert_file(rel, text);
    }
    let text_v = emit_text_v(&spec, &cluster, &shape, &domains, &schema, &core_list).unwrap();
    write_emitted_crate(crate_dir, emitted.files());
    (emitted, text_v)
}

fn run_clippy(crate_dir: &Path, target_dir: &Path, explore: bool) {
    let mut cmd = Command::new("cargo");
    let _c1 = cmd.args([
        "clippy",
        "--offline",
        "--manifest-path",
        crate_dir.join("Cargo.toml").to_str().unwrap(),
        "--target-dir",
        target_dir.to_str().unwrap(),
        "--all-targets",
    ]);
    if explore {
        let _c2 = cmd.args(["--features", "explore"]);
    }
    let _c3 = cmd.args(["--", "-D", "warnings"]);
    let out = cmd.output().unwrap();
    assert!(
        out.status.success(),
        "cargo clippy (explore={explore}) failed on {}:\nstdout:\n{}\nstderr:\n{}",
        crate_dir.display(),
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
}

fn emit_toml_for_sweep(
    spec: &ultrastate_rust::PrintedSpec,
    shape: &CoreShape,
    domains: &CoreDomains,
    cl: &CoreList,
    mode: ManifestMode,
    sweep: &SweepDep,
) -> String {
    let emitted = emit_rust_crate_with_sweep(spec, shape, domains, cl, mode, sweep).unwrap();
    emitted.files().get("Cargo.toml").unwrap().clone()
}

#[test]
fn test_manifest_sweep_modes_pure_rust() {
    let root = repo_root();
    let rev = "0123456789abcdef0123456789abcdef01234567";
    let sweep_path = root.join("crates/ultrastate_sweep");
    if !crate::utils_tests::has_rocq("test_manifest_sweep_modes_pure_rust") {
        return;
    }
    let counter = root.join("conformance/fixtures/rocq/counter/rocq");
    let cl = CoreList::parse(
        "crate counter_core\ncluster CounterCluster\nset full\ninstance mkConstants 2 2\n",
    )
    .unwrap();
    let tool = RocqTool::find(&counter, None, None).unwrap();
    let (spec, _) = RocqReader::new(tool)
        .read_with_cluster(&counter, &cl)
        .unwrap();
    let shape = CoreShape::validate(&spec).unwrap();
    let domains = CoreDomains::analyze(&spec, &shape, &cl).unwrap();

    let none_toml = emit_toml_for_sweep(
        &spec,
        &shape,
        &domains,
        &cl,
        ManifestMode::Standalone,
        &SweepDep::None,
    );
    assert!(!none_toml.contains("ultrastate_sweep") && !none_toml.contains("[features]"));

    let ws_toml = emit_toml_for_sweep(
        &spec,
        &shape,
        &domains,
        &cl,
        ManifestMode::Workspace,
        &SweepDep::Workspace,
    );
    assert!(ws_toml.contains("explore = [\"dep:ultrastate_sweep\"]"));
    assert!(ws_toml.contains("ultrastate_sweep = { workspace = true, optional = true }"));
    assert!(!ws_toml.contains("default ="));

    let path_toml = emit_toml_for_sweep(
        &spec,
        &shape,
        &domains,
        &cl,
        ManifestMode::Standalone,
        &SweepDep::Path(sweep_path.to_str().unwrap().to_owned()),
    );
    assert!(path_toml.contains("explore = [\"dep:ultrastate_sweep\"]"));
    assert!(path_toml.contains("optional = true"));
    assert!(path_toml.contains(&format!("path = \"{}\"", sweep_path.display())));

    let git_toml = emit_toml_for_sweep(
        &spec,
        &shape,
        &domains,
        &cl,
        ManifestMode::Standalone,
        &SweepDep::Git {
            rev: rev.to_owned(),
        },
    );
    assert!(git_toml.contains("https://github.com/ultragraphdb/ultrastate.git"));
    assert!(git_toml.contains(&format!("rev = \"{rev}\"")));
    assert!(git_toml.contains("optional = true") && !git_toml.contains("default ="));
}

const COUNTER_STILL_X: &str = r"
Definition still_at (p : Z) (e : Event) (sx : StateX) : bool :=
  let r := Step (nodesX sx p) e in
  negb (Node_eqb (node r) (nodesX sx p) &&
        forallb (fun m => existsb (Message_eqb m) (netX sx)) (out r)) ||
  (let new_ := match e with
    | Tell _ => if count (nodesX sx p) =? Max then fullX sx ++ [p] else fullX sx
    | _ => fullX sx
    end in
   forallb (fun y => existsb (Z.eqb y) (fullX sx)) new_ &&
   forallb (fun y => existsb (Z.eqb y) new_) (fullX sx)).
Definition stillX (sx : StateX) : bool :=
  forallb (fun p =>
    forallb (fun e => still_at p e sx) local_events &&
    forallb (fun m => if to_of m =? p then still_at p (of_message m) sx else true) (netX sx))
    (members N).
Theorem stillX_ok : forall sx, stillX sx = true -> True.
Proof. intros. exact I. Qed.
";

pub(super) fn copy_rocq_dir_with_still(src: &Path, dst: &Path, still_snippet: &str) {
    std::fs::create_dir_all(dst.join("out")).unwrap();
    let _c1 = std::fs::copy(src.join("proof.txt"), dst.join("proof.txt")).unwrap();
    let _c2 = std::fs::copy(src.join("out/Spec.v"), dst.join("out/Spec.v")).unwrap();
    let exec_text = std::fs::read_to_string(src.join("out/Exec.v")).unwrap();
    let patched = if exec_text.contains("Definition stillX") {
        exec_text
    } else {
        exec_text.replacen("End Exec.", &format!("{still_snippet}\nEnd Exec."), 1)
    };
    std::fs::write(dst.join("out/Exec.v"), patched).unwrap();
}

#[test]
fn test_paxos_single_explorer_builds_clean() {
    if !crate::utils_tests::has_rocq("test_paxos_single_explorer_builds_clean") {
        return;
    }
    let root = repo_root();
    let work = root.join("target/tmp/ultrastate_rust_explore_paxos_single");
    let _rm = std::fs::remove_dir_all(&work);
    let target_dir = work.join("cargo-target");
    let sweep_dep = SweepDep::Path(
        root.join("crates/ultrastate_sweep")
            .to_str()
            .unwrap()
            .to_owned(),
    );
    let rocq_dir = root.join("examples/paxos/paxos_single/rocq");
    let core_txt = "crate paxos_single_core\ncluster SynodCluster\nset votes\nsearch covering\ncovered Consistent\nstill proved\ninstance mkConstants 3 1 1 false\n";
    let crate_dir = work.join("out/paxos_single_core");
    let _emitted = emit_cluster_to_dir(&rocq_dir, core_txt, &crate_dir, &sweep_dep);
    for explore in [false, true] {
        let mut cmd = Command::new("cargo");
        let _c1 = cmd.env("RUSTFLAGS", "-D warnings").args([
            "check",
            "--offline",
            "--manifest-path",
            crate_dir.join("Cargo.toml").to_str().unwrap(),
            "--target-dir",
            target_dir.to_str().unwrap(),
            "--all-targets",
        ]);
        if explore {
            let _c2 = cmd.args(["--features", "explore"]);
        }
        let out = cmd.output().unwrap();
        assert!(
            out.status.success(),
            "paxos_single cargo check (explore={explore}) failed:\nstdout:\n{}\nstderr:\n{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
    }
}

struct ExploreCtx {
    work: PathBuf,
    target_dir: PathBuf,
    sweep_dep: SweepDep,
    lib_dir: PathBuf,
    step_dir: PathBuf,
    cluster_dir: PathBuf,
}

fn run_states_and_check_metadata(
    label: &str,
    crate_dir: &Path,
    target_dir: &Path,
    case_dir: &Path,
    text_v: &str,
    is_cov: bool,
) -> PathBuf {
    let build = Command::new("cargo")
        .args([
            "build",
            "--offline",
            "--manifest-path",
            crate_dir.join("Cargo.toml").to_str().unwrap(),
            "--target-dir",
            target_dir.to_str().unwrap(),
            "--features",
            "explore",
            "--bin",
            "check",
        ])
        .output()
        .unwrap();
    assert!(
        build.status.success(),
        "{label} build failed: {}",
        String::from_utf8_lossy(&build.stderr)
    );
    let bin = target_dir.join("debug/check");
    let states_dir = case_dir.join("states");
    write_text_to_dir(case_dir, text_v).unwrap();
    for action in ["states", "read"] {
        let run = Command::new(&bin)
            .args([states_dir.to_str().unwrap(), action, "5"])
            .output()
            .unwrap();
        assert!(
            run.status.success(),
            "{label} {action} failed: {}",
            String::from_utf8_lossy(&run.stderr)
        );
    }
    let states_txt = std::fs::read_to_string(states_dir.join("states.txt")).unwrap();
    assert!(!states_txt.contains("violated "), "{states_txt}");
    if is_cov {
        assert!(states_txt.contains("search covering\n"), "{states_txt}");
        assert!(
            states_txt.contains("conditions Next_covers\n"),
            "{states_txt}"
        );
        assert!(
            states_txt.contains("covered FullIsFull FullIsFull_covered\n"),
            "{states_txt}"
        );
    } else {
        assert!(states_txt.contains("search full\n"), "{states_txt}");
    }
    let sweep_txt = std::fs::read_to_string(states_dir.join("sweep.txt")).unwrap();
    assert!(!sweep_txt.contains(", sec="), "{sweep_txt}");
    states_dir
}

fn verify_states_in_rocq(
    label: &str,
    ctx: &ExploreCtx,
    rocq_dir: &Path,
    case_dir: &Path,
    states_dir: &Path,
) {
    let proof_dir = case_dir.join("proof");
    std::fs::create_dir_all(&proof_dir).unwrap();
    for (src, dst) in [
        (rocq_dir.join("out/Spec.v"), "Spec.v"),
        (rocq_dir.join("out/Exec.v"), "Exec.v"),
        (states_dir.join("Text.v"), "Text.v"),
        (states_dir.join("Start.v"), "Start.v"),
    ] {
        let _c = std::fs::copy(src, proof_dir.join(dst)).unwrap();
    }
    for name in ["Spec.v", "Exec.v", "Text.v"] {
        let _o = rocq_compile(
            &ctx.lib_dir,
            &ctx.step_dir,
            &ctx.cluster_dir,
            &proof_dir,
            &proof_dir.join(name),
        );
    }
    let start_out = rocq_compile(
        &ctx.lib_dir,
        &ctx.step_dir,
        &ctx.cluster_dir,
        &proof_dir,
        &proof_dir.join("Start.v"),
    );
    assert!(
        start_out.contains("Closed under the global context"),
        "{label} Start.v:\n{start_out}"
    );
    for entry in std::fs::read_dir(states_dir).unwrap().flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        if name.starts_with("States_") && name.ends_with(".v") {
            let _c = std::fs::copy(entry.path(), proof_dir.join(&name)).unwrap();
            let s_out = rocq_compile(
                &ctx.lib_dir,
                &ctx.step_dir,
                &ctx.cluster_dir,
                &proof_dir,
                &proof_dir.join(&name),
            );
            assert!(
                s_out.contains("Closed under the global context"),
                "{label} {name}:\n{s_out}"
            );
        }
    }
}

fn verify_counter_mode(
    ctx: &ExploreCtx,
    label: &str,
    rocq_dir: &Path,
    core_txt: &str,
    is_cov: bool,
) {
    let case_dir = ctx.work.join(label);
    let crate_dir = case_dir.join("out/counter_core");
    let (emitted, text_v) = emit_cluster_to_dir(rocq_dir, core_txt, &crate_dir, &ctx.sweep_dep);
    let lib_rs = emitted.files().get("src/lib.rs").unwrap();
    assert!(lib_rs.contains("#![no_std]"));
    assert!(lib_rs.contains("#![forbid(unsafe_code)]"));
    for (rel, _) in emitted.library_sources() {
        assert!(!rel.starts_with("src/bin/"), "unexpected bin source {rel}");
    }
    run_clippy(&crate_dir, &ctx.target_dir, false);
    run_clippy(&crate_dir, &ctx.target_dir, true);
    let states_dir = run_states_and_check_metadata(
        label,
        &crate_dir,
        &ctx.target_dir,
        &case_dir,
        &text_v,
        is_cov,
    );
    verify_states_in_rocq(label, ctx, rocq_dir, &case_dir, &states_dir);
}

#[test]
fn test_counter_full_and_covering_states_and_rocq_verify() {
    if !crate::utils_tests::has_rocq("test_counter_full_and_covering_states_and_rocq_verify") {
        return;
    }
    let root = repo_root();
    let work = root.join("target/tmp/ultrastate_rust_explore_emit");
    let _rm = std::fs::remove_dir_all(&work);
    let (lib_dir, step_dir, cluster_dir) = compile_shared(&work);
    let ctx = ExploreCtx {
        target_dir: work.join("cargo-target"),
        sweep_dep: SweepDep::Path(
            root.join("crates/ultrastate_sweep")
                .to_str()
                .unwrap()
                .to_owned(),
        ),
        work,
        lib_dir,
        step_dir,
        cluster_dir,
    };

    let counter_cov_rocq = ctx.work.join("counter_cov_src/rocq");
    copy_rocq_dir_with_still(
        &root.join("conformance/fixtures/rocq/counter/rocq"),
        &counter_cov_rocq,
        COUNTER_STILL_X,
    );

    verify_counter_mode(
        &ctx,
        "counter_full",
        &root.join("conformance/fixtures/rocq/counter/rocq"),
        "crate counter_core\ncluster CounterCluster\nset full\ninstance mkConstants 2 2\n",
        false,
    );
    verify_counter_mode(
        &ctx,
        "counter_cov",
        &counter_cov_rocq,
        "crate counter_core\ncluster CounterCluster\nset full\nsearch covering\ncovered FullIsFull\nstill computed\ninstance mkConstants 2 2\n",
        true,
    );
}
