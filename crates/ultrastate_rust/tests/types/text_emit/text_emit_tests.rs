// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::path::{Path, PathBuf};
use std::process::Command;

use ultrastate_rust::{
    check_text_on_disk, emit_text_v, write_text_to_dir, ClusterSchema, CoreDomains, CoreList,
    CoreShape, RocqReader, RocqTool,
};

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .to_path_buf()
}

fn rocq_compile(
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

fn compile_shared(work: &Path) -> (PathBuf, PathBuf, PathBuf) {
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

fn copy_rocq_dir_with_still(src: &Path, dst: &Path, still_snippet: &str) {
    std::fs::create_dir_all(dst.join("out")).unwrap();
    let _c1 = std::fs::copy(src.join("proof.txt"), dst.join("proof.txt")).unwrap();
    let _c2 = std::fs::copy(src.join("out/Spec.v"), dst.join("out/Spec.v")).unwrap();
    let exec_text = std::fs::read_to_string(src.join("out/Exec.v")).unwrap();
    let patched = exec_text.replacen("End Exec.", &format!("{still_snippet}\nEnd Exec."), 1);
    std::fs::write(dst.join("out/Exec.v"), patched).unwrap();
}

const VSR_STILL_X: &str = r"
Definition still_at (p : Z) (e : Event) (sx : StateX) : bool :=
  let r := Step (nodesX sx p) e in
  negb (Node_eqb (node r) (nodesX sx p) &&
        forallb (fun m => existsb (Message_eqb m) (netX sx)) (out r)) ||
  (list_eqb Commitment_eqb (committedX sx) (committedX sx ++ NewlyCommitted (node r) (committedX sx))).
Definition stillX (sx : StateX) : bool :=
  forallb (fun p =>
    forallb (fun e => still_at p e sx) local_events &&
    forallb (fun m => if to_of m =? p then still_at p (of_message m) sx else true) (netX sx))
    (members N).
Theorem stillX_ok : forall sx, stillX sx = true -> True.
Proof. intros. exact I. Qed.
";

struct TextCase {
    label: &'static str,
    folder: PathBuf,
    core_txt: &'static str,
    inst: &'static str,
    still_fn: &'static str,
    props: &'static [&'static str],
}

fn text_cases(root: &Path, vsr_rocq: PathBuf) -> [TextCase; 4] {
    [
        TextCase {
            label: "counter",
            folder: root.join("conformance/fixtures/rocq/counter/rocq"),
            core_txt: "crate counter_core\ncluster CounterCluster\nset full\ninstance mkConstants 2 2\n",
            inst: "mkConstants 2 2",
            still_fn: "(fun _ => true)",
            props: &["HeardOfFull", "FullIsFull"],
        },
        TextCase {
            label: "paxos_single",
            folder: root.join("examples/paxos/paxos_single/rocq"),
            core_txt: "crate paxos_single_core\ncluster SynodCluster\nset votes\nsearch covering\ncovered Consistent\nstill proved\ninstance mkConstants 3 1 1 false\n",
            inst: "mkConstants 3 1 1 false",
            still_fn: "(fun _ => true)",
            props: &["Consistent", "OutcomeChosen"],
        },
        TextCase {
            label: "paxos_multi",
            folder: root.join("examples/paxos/paxos_multi/rocq"),
            core_txt: "crate paxos_multi_core\ncluster ParliamentCluster\nset votes\nsearch covering\ncovered Consistent\nstill proved\ninstance mkConstants 3 1 1 1 false\n",
            inst: "mkConstants 3 1 1 1 false",
            still_fn: "(fun _ => true)",
            props: &["Consistent", "OutcomeChosen", "Ordering"],
        },
        TextCase {
            label: "vsr",
            folder: vsr_rocq,
            core_txt: "crate vsr_core\ncluster VsrCluster\nsearch covering\ncovered CommitInLog\nstill computed\ninstance mkConstants 3 1 1 1 1 1 2 true false\n",
            inst: "mkConstants 3 1 1 1 1 1 2 true false",
            still_fn: "Proof.Exec.stillX",
            props: &[
                "CommitInLog",
                "CommittedAgree",
                "CommittedKept",
                "CommittedSurvives",
            ],
        },
    ]
}

fn verify_text_case(
    lib_dir: &Path,
    step_dir: &Path,
    cluster_dir: &Path,
    work: &Path,
    case: &TextCase,
) {
    let core_list = CoreList::parse(case.core_txt).unwrap();
    let tool = RocqTool::find(&case.folder, None, None).unwrap();
    let (spec, cluster) = RocqReader::new(tool)
        .read_with_cluster(&case.folder, &core_list)
        .unwrap();
    let cluster = cluster.unwrap();
    let shape = CoreShape::validate(&spec).unwrap();
    let domains = CoreDomains::analyze(&spec, &shape, &core_list).unwrap();
    let schema = ClusterSchema::analyze(&spec, &cluster, &shape, &domains, &core_list).unwrap();
    let text_v = emit_text_v(&spec, &cluster, &shape, &domains, &schema, &core_list).unwrap();

    let case_dir = work.join(case.label);
    let proof_dir = case_dir.join("proof");
    std::fs::create_dir_all(&proof_dir).unwrap();
    write_text_to_dir(&case_dir, &text_v).unwrap();
    check_text_on_disk(&case_dir, &text_v).unwrap();

    for (src, dst) in [
        (case.folder.join("out/Spec.v"), "Spec.v"),
        (case.folder.join("out/Exec.v"), "Exec.v"),
        (case_dir.join("states/Text.v"), "Text.v"),
    ] {
        let _c = std::fs::copy(src, proof_dir.join(dst)).unwrap();
        let _s = rocq_compile(
            lib_dir,
            step_dir,
            cluster_dir,
            &proof_dir,
            &proof_dir.join(dst),
        );
    }

    let mut truths = "UltraCluster.Compare.Told".to_owned();
    for p in case.props.iter().rev() {
        truths = format!("(UltraCluster.Compare.Truth (Proof.Exec.{p}X x) {truths})");
    }
    let probe_text = format!(
        "From Stdlib Require Import ZArith.\n\
         From UltraCluster Require Import Compare.\n\
         From Proof Require Import Spec Exec Text.\n\
         Open Scope Z_scope.\n\
         #[local] Instance sizes_of_core : Constants := ({}).\n\
         Definition compared :=\n  \
           UltraCluster.Compare.compare Proof.Text.read' Proof.Text.inside' Proof.Text.state_same'\n    \
             Proof.Exec.nextX Proof.Text.after' {}\n    \
             (fun x => {truths}).\n\
         Lemma stated : Proof.Text.sizes' = sizes_of_core /\\ Proof.Text.compare' = compared.\n\
         Proof. split; reflexivity. Qed.\n\
         Print Assumptions Text.agree_means.\n\
         Print Assumptions Text.inside_ok.\n\
         Print Assumptions Text.agree_inside.\n",
        case.inst, case.still_fn
    );
    let probe_path = proof_dir.join("Probe.v");
    std::fs::write(&probe_path, probe_text).unwrap();
    let stdout = rocq_compile(lib_dir, step_dir, cluster_dir, &proof_dir, &probe_path);
    assert_eq!(
        stdout.matches("Closed under the global context").count(),
        3,
        "{} expected 3 closed assumptions, got:\n{stdout}",
        case.label
    );
}

#[test]
fn test_text_emit_compiles_four_specs_and_passes_gate_probe() {
    if !crate::utils_tests::has_rocq("test_text_emit_compiles_four_specs_and_passes_gate_probe") {
        return;
    }
    let root = repo_root();
    let work = root.join("target/tmp/ultrastate_rust_text_emit");
    let _rm = std::fs::remove_dir_all(&work);
    let (lib_dir, step_dir, cluster_dir) = compile_shared(&work);

    let vsr_rocq = work.join("vsr_src/rocq");
    copy_rocq_dir_with_still(&root.join("examples/vsr/rocq"), &vsr_rocq, VSR_STILL_X);

    for case in &text_cases(&root, vsr_rocq) {
        verify_text_case(&lib_dir, &step_dir, &cluster_dir, &work, case);
    }
}
