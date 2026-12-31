// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::path::{Path, PathBuf};
use std::process::Command;

use ultrastate_rust::{
    emit_check_rs, emit_lemmas, emit_rust_crate, rocq_arm_reads, verify_reads, CoreDomains,
    CoreList, CoreShape, ManifestMode, RocqReader, RocqTool, DEFAULT_ARM_BUDGET,
};

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .to_path_buf()
}

fn rocq_compile(lib_dir: &Path, step_dir: &Path, proof_dir: Option<&Path>, file: &Path) {
    let mut cmd = Command::new("rocq");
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

fn compile_shared_libs(work: &Path) -> (PathBuf, PathBuf) {
    let lib_dir = work.join("lib");
    let step_dir = work.join("step");
    std::fs::create_dir_all(&lib_dir).unwrap();
    std::fs::create_dir_all(&step_dir).unwrap();
    let root = repo_root();
    for f in [
        "Ranges.v",
        "Majority.v",
        "Tactic.v",
        "Update.v",
        "Finite.v",
        "Sequences.v",
        "Tables.v",
        "Cluster.v",
    ] {
        let dst = lib_dir.join(f);
        let _b = std::fs::copy(root.join("rocq/lib").join(f), &dst).unwrap();
        rocq_compile(&lib_dir, &step_dir, None, &dst);
    }
    for f in ["Step.v", "Cover.v"] {
        let dst = step_dir.join(f);
        let _b = std::fs::copy(root.join("rocq/step").join(f), &dst).unwrap();
        rocq_compile(&lib_dir, &step_dir, None, &dst);
    }
    (lib_dir, step_dir)
}

fn generate_and_run_check(
    tag: &str,
    folder: &Path,
    core_txt: &str,
    release: bool,
) -> (PathBuf, PathBuf, Vec<String>, String) {
    let base = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join("ultrastate_rust_feature_targets")
        .join(tag);
    let _gone = std::fs::remove_dir_all(&base);
    let crate_dir = base.join("crate");
    let proof_dir = base.join("proof");
    std::fs::create_dir_all(&proof_dir).unwrap();

    let core = CoreList::parse(core_txt).unwrap();
    let tool = RocqTool::find(&repo_root(), None, None).unwrap();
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
    let types_rs = emitted.files().get("src/types.rs").unwrap().clone();
    emitted.insert_file("src/bin/check.rs".to_owned(), check_rs);
    for (rel, text) in emitted.files() {
        let full = crate_dir.join(rel);
        std::fs::create_dir_all(full.parent().unwrap()).unwrap();
        std::fs::write(full, text).unwrap();
    }

    let manifest = crate_dir.join("Cargo.toml");
    build_and_run_check(tag, &manifest, &proof_dir, release);
    let arms: Vec<String> = plans.iter().map(|p| p.arm().to_owned()).collect();
    for arm in &arms {
        assert!(
            proof_dir.join(format!("Cases_{arm}.v")).exists(),
            "{tag}: missing Cases_{arm}.v"
        );
    }
    (base, proof_dir, arms, types_rs)
}

fn build_and_run_check(tag: &str, manifest: &Path, proof_dir: &Path, release: bool) {
    let check_build = Command::new("cargo")
        .args([
            "check",
            "--offline",
            "--manifest-path",
            manifest.to_str().unwrap(),
            "--all-targets",
        ])
        .output()
        .unwrap();
    assert!(
        check_build.status.success(),
        "{tag} cargo check failed:\n{}",
        String::from_utf8_lossy(&check_build.stderr)
    );

    let mut run_cmd = Command::new("cargo");
    let _cmd = run_cmd.arg("run").arg("--offline");
    if release {
        let _rel = run_cmd.arg("--release");
    }
    let run = run_cmd
        .args([
            "--manifest-path",
            manifest.to_str().unwrap(),
            "--bin",
            "check",
            "--",
            proof_dir.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert!(
        run.status.success(),
        "{tag} check binary failed:\n{}",
        String::from_utf8_lossy(&run.stderr)
    );
    assert!(proof_dir.join("Lib.v").exists(), "{tag}: missing Lib.v");
    assert!(proof_dir.join("Init.v").exists(), "{tag}: missing Init.v");
}

fn write_synthetic_spec(tag: &str, spec_v: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join("ultrastate_rust_synth_specs")
        .join(tag);
    let _gone = std::fs::remove_dir_all(&dir);
    let rocq_dir = dir.join("rocq");
    std::fs::create_dir_all(&rocq_dir).unwrap();
    std::fs::write(rocq_dir.join("Spec.v"), spec_v).unwrap();
    rocq_dir
}

#[test]
fn test_timers_counter_paxos_check_binaries_emit_v_files() {
    if !crate::utils_tests::has_rocq("test_timers_counter_paxos_check_binaries_emit_v_files") {
        return;
    }
    let root = repo_root();
    let _t = generate_and_run_check(
        "timers",
        &root.join("conformance/fixtures/rocq/timers/rocq"),
        "crate timers_core\ninstance mkConstants 2 3\n",
        false,
    );
    let _c = generate_and_run_check(
        "counter",
        &root.join("conformance/fixtures/rocq/counter/rocq"),
        "crate counter_core\ninstance mkConstants 3 2\n",
        false,
    );
    let _p = generate_and_run_check(
        "paxos_single",
        &root.join("examples/paxos/paxos_single/rocq"),
        "crate paxos_single_core\ninstance mkConstants 3 1 1 false\n",
        true,
    );
}

const TABLE_SPEC_V: &str = r"From Stdlib Require Import ZArith List Bool.
From UltraState Require Import Ranges Update Tables.
Import ListNotations.
Open Scope Z_scope.

Class Constants := mkConstants { Width : Z }.
Record Node := mkNode { vals : Z -> Z }.
Record Msg := mkMsg { snap : list Z }.
Inductive Event :=
| SetAt (idx : Z) (v : Z)
| Load (t : list Z).
Record NodeOut := mkOut { node : Node; out : list Msg }.

Section TableSpec.
Context {C : Constants}.
Definition NodeOK (s : Node) : Prop := forall x, 0 <= x <= Width - 1 -> 0 <= vals s x <= 2.
Definition MsgOK (m : Msg) : Prop := is_table 0 (Width - 1) (snap m) /\ forall x, In x (snap m) -> 0 <= x <= 2.
Definition EventOK (e : Event) : Prop :=
  match e with
  | SetAt i v => 0 <= i < Width /\ 0 <= v <= 2
  | Load t => is_table 0 (Width - 1) t /\ forall x, In x t -> 0 <= x <= 2
  end.
Definition InitNode : Node := mkNode (fun _ => 0).
Definition Step (s : Node) (e : Event) : NodeOut :=
  match e with
  | SetAt i v =>
      let ns := mkNode (upd (vals s) i v) in
      mkOut ns [mkMsg (tabulate 0 (Width - 1) (fun x => vals ns x))]
  | Load t => mkOut (mkNode (fun x => look 0 0 t x)) []
  end.
Definition Assumptions : Prop := 0 < Width.
End TableSpec.
";

#[test]
fn test_synthetic_table_feature_and_rocq_lemmas() {
    if !crate::utils_tests::has_rocq("test_synthetic_table_feature_and_rocq_lemmas") {
        return;
    }
    let rocq_dir = write_synthetic_spec("table", TABLE_SPEC_V);
    let core_txt = "crate table_core\ninstance mkConstants 2\n";
    let (base, proof_dir, _arms, _types_rs) =
        generate_and_run_check("table", &rocq_dir, core_txt, false);
    let (lib_dir, step_dir) = compile_shared_libs(&base);
    let _b = std::fs::copy(rocq_dir.join("Spec.v"), proof_dir.join("Spec.v")).unwrap();

    let core = CoreList::parse(core_txt).unwrap();
    let tool = RocqTool::find(&repo_root(), None, None).unwrap();
    let spec = RocqReader::new(tool).read_spec(&rocq_dir, &core).unwrap();
    let shape = CoreShape::validate(&spec).unwrap();
    let domains = CoreDomains::analyze(&spec, &shape, &core).unwrap();
    let reads = rocq_arm_reads(&spec, &shape).unwrap();
    let (_check_rs, plans) = emit_check_rs(
        core.crate_name(),
        &spec,
        &shape,
        &domains,
        &reads,
        DEFAULT_ARM_BUDGET,
    )
    .unwrap();
    let lemmas = emit_lemmas(&spec, &shape, &domains, &reads, &plans).unwrap();
    for (name, text) in &lemmas {
        std::fs::write(proof_dir.join(name), text).unwrap();
    }
    for f in [
        "Spec.v",
        "Names.v",
        "Lib.v",
        "Init.v",
        "Step_index.v",
        "Step_closed.v",
    ] {
        rocq_compile(&lib_dir, &step_dir, Some(&proof_dir), &proof_dir.join(f));
    }
}

const SEQ_SPEC_V: &str = r"From Stdlib Require Import ZArith List Bool.
From UltraState Require Import Ranges Sequences.
Import ListNotations.
Open Scope Z_scope.

Class Constants := mkConstants { Cap : Z }.
Record Node := mkNode { buf : list Z; last : Z; empty : bool }.
Record Msg := mkMsg { val : Z }.
Inductive Event :=
| Push (v : Z)
| Peek.
Record NodeOut := mkOut { node : Node; out : list Msg }.

Section SeqSpec.
Context {C : Constants}.
Definition NodeOK (s : Node) : Prop :=
  len (buf s) <= Cap /\ (forall x, In x (buf s) -> 0 <= x <= 2) /\
  0 <= last s <= 2.
Definition MsgOK (m : Msg) : Prop := 0 <= val m <= 2.
Definition EventOK (e : Event) : Prop :=
  match e with
  | Push v => 0 <= v <= 2
  | Peek => True
  end.
Definition InitNode : Node := mkNode [] 0 true.
Definition Step (s : Node) (e : Event) : NodeOut :=
  match e with
  | Push v =>
      if len (buf s) <? Cap then mkOut (mkNode (v :: buf s) v false) [] else mkOut s []
  | Peek =>
      mkOut (mkNode (buf s) (elt 0 (buf s) 1) (nilb (buf s))) []
  end.
Definition Assumptions : Prop := 0 < Cap.
End SeqSpec.
";

#[test]
fn test_synthetic_seq_len_elt_nilb() {
    if !crate::utils_tests::has_rocq("test_synthetic_seq_len_elt_nilb") {
        return;
    }
    let rocq_dir = write_synthetic_spec("seq", SEQ_SPEC_V);
    let _res = generate_and_run_check(
        "seq",
        &rocq_dir,
        "crate seq_core\ninstance mkConstants 2\n",
        false,
    );
}

const MULTI_OUT_SPEC_V: &str = r"From Stdlib Require Import ZArith List Bool.
From UltraState Require Import Ranges.
Import ListNotations.
Open Scope Z_scope.

Class Constants := mkConstants { Peers : Z }.
Record Node := mkNode { count : Z }.
Inductive Msg : Set := Ping (to : Z).
Inductive Event : Set := Broadcast.
Record NodeOut := mkOut { node : Node; out : list Msg }.

Section MultiOutSpec.
Context {C : Constants}.
Definition NodeOK (s : Node) : Prop := 0 <= count s <= 2.
Definition MsgOK (m : Msg) : Prop := match m with Ping t => 0 <= t < Peers end.
Definition EventOK (e : Event) : Prop := match e with Broadcast => True end.
Definition InitNode : Node := mkNode 0.
Definition Step (s : Node) (e : Event) : NodeOut :=
  match e with
  | Broadcast =>
      if count s <? 2
      then mkOut (mkNode (count s + 1)) [Ping 0; Ping 1]
      else mkOut s []
  end.
Definition Assumptions : Prop := Peers = 2.
End MultiOutSpec.
";

#[test]
fn test_synthetic_multi_out_uses_bounded_seq() {
    if !crate::utils_tests::has_rocq("test_synthetic_multi_out_uses_bounded_seq") {
        return;
    }
    let rocq_dir = write_synthetic_spec("multi_out", MULTI_OUT_SPEC_V);
    let (_base, _proof, _arms, types_rs) = generate_and_run_check(
        "multi_out",
        &rocq_dir,
        "crate multi_out_core\ninstance mkConstants 2\n",
        false,
    );
    assert!(
        types_rs.contains("out: OutSeq"),
        "expected bounded OutSeq on NodeOut, got:\n{types_rs}"
    );
    assert!(
        !types_rs.contains("out: Option<"),
        "multi-element out must not use Option<T>:\n{types_rs}"
    );
}

const SET2D_SPEC_V: &str = r"From Stdlib Require Import ZArith List Bool.
From UltraState Require Import Ranges Update.
Import ListNotations.
Open Scope Z_scope.

Class Constants := mkConstants { N : Z }.
Record Node := mkNode { seen : Z -> Z -> bool }.
Record Msg := mkMsg { ok : bool }.
Inductive Event :=
| Mark (i : Z) (j : Z)
| Clear (i : Z) (j : Z)
| Toggle (i : Z) (j : Z).
Record NodeOut := mkOut { node : Node; out : list Msg }.

Section Set2DSpec.
Context {C : Constants}.
Definition NodeOK (s : Node) : Prop :=
  forall x, 0 <= x < N -> forall y, 0 <= y < N -> seen s x y = true -> 0 <= y < N.
Definition MsgOK (m : Msg) : Prop := True.
Definition EventOK (e : Event) : Prop :=
  match e with
  | Mark i j => 0 <= i < N /\ 0 <= j < N
  | Clear i j => 0 <= i < N /\ 0 <= j < N
  | Toggle i j => 0 <= i < N /\ 0 <= j < N
  end.
Definition InitNode : Node := mkNode (fun _ _ => false).
Definition Step (s : Node) (e : Event) : NodeOut :=
  match e with
  | Mark i j =>
      let row := seen s i in
      mkOut (mkNode (upd (seen s) i (upd row j true))) [mkMsg (row j)]
  | Clear i j =>
      mkOut (mkNode (upd (seen s) i (upd (seen s i) j false))) [mkMsg (seen s i j)]
  | Toggle i j =>
      mkOut (mkNode (upd (seen s) i (upd (seen s i) j (negb (seen s i j))))) [mkMsg (seen s i j)]
  end.
Definition Assumptions : Prop := N = 2.
End Set2DSpec.
";

#[test]
fn test_synthetic_set2d_emits_array_of_set() {
    if !crate::utils_tests::has_rocq("test_synthetic_set2d_emits_array_of_set") {
        return;
    }
    let rocq_dir = write_synthetic_spec("set2d", SET2D_SPEC_V);
    let (base, _proof, _arms, types_rs) = generate_and_run_check(
        "set2d",
        &rocq_dir,
        "crate set2d_core\ninstance mkConstants 2\n",
        false,
    );
    assert!(
        types_rs.contains("[Set; 2]"),
        "expected [Set; 2] field type for Z -> Z -> bool, got:\n{types_rs}"
    );
    let step_rs = std::fs::read_to_string(base.join("crate/src/step.rs")).unwrap();
    assert!(step_rs.contains(".with("), "{step_rs}");
    assert!(step_rs.contains(".without("), "{step_rs}");
    assert!(step_rs.contains(".set_to("), "{step_rs}");
}
