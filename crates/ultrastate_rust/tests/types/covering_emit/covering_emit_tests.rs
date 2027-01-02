// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::path::{Path, PathBuf};
use std::process::Command;

use ultrastate_rust::{
    check_covering_on_disk, emit_covering, write_covering_to_dir, ClusterSchema, CoreDomains,
    CoreList, CoreShape, RocqReader, RocqTool,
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

fn assert_closed(
    lib_dir: &Path,
    step_dir: &Path,
    cluster_dir: &Path,
    proof_dir: &Path,
    imports: &[&str],
    theorems: &[&str],
) {
    let mut text = format!("From Proof Require Import {}.\n", imports.join(" "));
    for thm in theorems {
        text.push_str(&format!("Print Assumptions {thm}.\n"));
    }
    let probe = proof_dir.join("_assumptions_probe.v");
    std::fs::write(&probe, text).unwrap();
    let stdout = rocq_compile(lib_dir, step_dir, cluster_dir, proof_dir, &probe);
    let closed_count = stdout.matches("Closed under the global context").count();
    assert_eq!(
        closed_count,
        theorems.len(),
        "expected {} closed assumptions for {theorems:?}, got:\n{stdout}",
        theorems.len()
    );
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
    let patched = if exec_text.contains("Definition stillX") {
        exec_text
    } else {
        let updated = exec_text.replacen("End Exec.", &format!("{still_snippet}\nEnd Exec."), 1);
        assert_ne!(exec_text, updated, "expected `End Exec.` in Exec.v");
        updated
    };
    std::fs::write(dst.join("out/Exec.v"), patched).unwrap();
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

Theorem stillX_ok : forall sx, stillX sx = true ->
  forall p e, Member N p ->
    (LocalEventOK e \/ exists m, In m (netX sx) /\ to_of m = p /\ e = of_message m) ->
    let r := Step (nodesX sx p) e in
    NodeEq (node r) (nodesX sx p) ->
    (forall m, In m (out r) -> In m (netX sx)) ->
    forall x, full (den sx) x <->
      match e with
      | Tell _ => if count (nodes (den sx) p) =? Max then full (den sx) x \/ x = p else full (den sx) x
      | _ => full (den sx) x
      end.
Proof.
  intros sx Hstill p e Hp He r Hnode Hnet x.
  unfold stillX in Hstill. rewrite forallb_forall in Hstill.
  specialize (Hstill p (proj2 (members_in N p) Hp)).
  apply andb_true_iff in Hstill. destruct Hstill as [Hloc Hmsg].
  assert (Hat : still_at p e sx = true).
  { destruct He as [He|[m [Hm [Hto ->]]]].
    - rewrite forallb_forall in Hloc. apply Hloc, local_events_ok, He.
    - rewrite forallb_forall in Hmsg. specialize (Hmsg m Hm).
      rewrite (proj2 (Z.eqb_eq _ _) Hto) in Hmsg. exact Hmsg. }
  unfold still_at in Hat. fold r in Hat.
  assert (Hquiet : Node_eqb (node r) (nodesX sx p) &&
                   forallb (fun m => existsb (Message_eqb m) (netX sx)) (out r) = true).
  { apply andb_true_iff. split.
    - apply NodeEq_ok. exact Hnode.
    - rewrite forallb_forall. intros m Hm. apply existsb_exists.
      exists m. split; [apply Hnet, Hm | apply Message_eqb_ok; reflexivity]. }
  rewrite Hquiet in Hat. simpl in Hat.
  apply andb_true_iff in Hat. destruct Hat as [HL HR].
  rewrite forallb_forall in HL, HR.
  cbn [nodes full den].
  destruct e; simpl in *; try tauto.
  destruct (count (nodesX sx p) =? Max); [|tauto].
  split; intro Hx.
  - left. exact Hx.
  - destruct Hx as [Hx|Hx]; [exact Hx|].
    subst x.
    assert (Hin : In p (fullX sx ++ [p])) by (apply in_or_app; right; left; reflexivity).
    specialize (HL p Hin). apply existsb_exists in HL.
    destruct HL as [y [Hy Heq]]. apply Z.eqb_eq in Heq. subst y. exact Hy.
Qed.
";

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

Theorem stillX_ok : forall sx, stillX sx = true ->
  forall p e, Member N p ->
    (LocalEventOK e \/ exists m, In m (netX sx) /\ to_of m = p /\ e = of_message m) ->
    let r := Step (nodesX sx p) e in
    NodeEq (node r) (nodesX sx p) ->
    (forall m, In m (out r) -> In m (netX sx)) ->
    committed (den sx) = committed (den sx) ++ NewlyCommitted (node r) (committed (den sx)).
Proof.
  intros sx Hstill p e Hp He r Hnode Hnet.
  unfold stillX in Hstill. rewrite forallb_forall in Hstill.
  specialize (Hstill p (proj2 (members_in N p) Hp)).
  apply andb_true_iff in Hstill. destruct Hstill as [Hloc Hmsg].
  assert (Hat : still_at p e sx = true).
  { destruct He as [He|[m [Hm [Hto ->]]]].
    - rewrite forallb_forall in Hloc. apply Hloc, local_events_ok, He.
    - rewrite forallb_forall in Hmsg. specialize (Hmsg m Hm).
      rewrite (proj2 (Z.eqb_eq _ _) Hto) in Hmsg. exact Hmsg. }
  unfold still_at in Hat. fold r in Hat.
  assert (Hquiet : Node_eqb (node r) (nodesX sx p) &&
                   forallb (fun m => existsb (Message_eqb m) (netX sx)) (out r) = true).
  { apply andb_true_iff. split.
    - apply NodeEq_ok. exact Hnode.
    - rewrite forallb_forall. intros m Hm. apply existsb_exists.
      exists m. split; [apply Hnet, Hm | apply Message_eqb_ok; reflexivity]. }
  rewrite Hquiet in Hat. simpl in Hat.
  exact (proj2 (d_list Commitment_eqb Commitment_eqb_ok _ _) Hat).
Qed.
";

struct CoveringCase {
    label: &'static str,
    folder: PathBuf,
    core_txt: &'static str,
    stub_files: Vec<&'static str>,
    checks: Vec<(&'static str, &'static str)>,
}

fn covering_cases(root: &Path, counter_rocq: PathBuf, vsr_rocq: PathBuf) -> Vec<CoveringCase> {
    vec![
        CoveringCase {
            label: "paxos_single",
            folder: root.join("examples/paxos/paxos_single/rocq"),
            core_txt: "crate paxos_single_core\ncluster SynodCluster\nset votes\nsearch covering\ncovered Consistent\ncovered OutcomeChosen\nstill proved\ninstance mkConstants 3 1 1 false\n",
            stub_files: vec!["Covered_OutcomeChosen.v"],
            checks: vec![
                ("Order", "Covers_refl"),
                ("Order", "Covers_trans"),
                ("Next", "Next_covers"),
                ("Still", "Still_all"),
                ("Covered_Consistent", "Consistent_covered"),
            ],
        },
        CoveringCase {
            label: "paxos_multi",
            folder: root.join("examples/paxos/paxos_multi/rocq"),
            core_txt: "crate paxos_multi_core\ncluster ParliamentCluster\nset votes\nsearch covering\ncovered Consistent\ncovered OutcomeChosen\ncovered Ordering\nstill proved\ninstance mkConstants 3 1 1 1 false\n",
            stub_files: vec!["Covered_OutcomeChosen.v", "Covered_Ordering.v"],
            checks: vec![
                ("Order", "Covers_refl"),
                ("Order", "Covers_trans"),
                ("Next", "Next_covers"),
                ("Still", "Still_all"),
                ("Covered_Consistent", "Consistent_covered"),
            ],
        },
        CoveringCase {
            label: "vsr",
            folder: vsr_rocq,
            core_txt: "crate vsr_core\ncluster VsrCluster\nsearch covering\ncovered CommitInLog\ncovered CommittedAgree\ncovered CommittedKept\nstill computed\ninstance mkConstants 3 1 1 1 1 1 2 true false\n",
            stub_files: vec![],
            checks: vec![
                ("Order", "Covers_refl"),
                ("Order", "Covers_trans"),
                ("Next", "Next_covers"),
                ("Still", "Still_computed"),
                ("Covered_CommitInLog", "CommitInLog_covered"),
                ("Covered_CommittedAgree", "CommittedAgree_covered"),
                ("Covered_CommittedKept", "CommittedKept_covered"),
            ],
        },
        CoveringCase {
            label: "counter",
            folder: counter_rocq,
            core_txt: "crate counter_core\ncluster CounterCluster\nset full\nsearch covering\ncovered FullIsFull\nstill computed\ninstance mkConstants 2 2\n",
            stub_files: vec![],
            checks: vec![
                ("Order", "Covers_refl"),
                ("Order", "Covers_trans"),
                ("Next", "Next_covers"),
                ("Still", "Still_computed"),
                ("Covered_FullIsFull", "FullIsFull_covered"),
            ],
        },
    ]
}

fn compile_and_check_covering(
    lib_dir: &Path,
    step_dir: &Path,
    cluster_dir: &Path,
    case_dir: &Path,
    proof_dir: &Path,
    case: &CoveringCase,
    covering: &ultrastate_rust::CoveringFiles,
) {
    for name in ["Spec.v", "Exec.v"] {
        let _c = std::fs::copy(case.folder.join("out").join(name), proof_dir.join(name)).unwrap();
        let _s = rocq_compile(
            lib_dir,
            step_dir,
            cluster_dir,
            proof_dir,
            &proof_dir.join(name),
        );
    }
    for fname in covering.order() {
        if case.stub_files.contains(&fname.as_str()) {
            let text = covering.files().get(fname).unwrap();
            assert!(
                text.contains("rocq/cluster/hand/"),
                "{} {fname}: {text}",
                case.label
            );
            continue;
        }
        let _cf =
            std::fs::copy(case_dir.join("covering").join(fname), proof_dir.join(fname)).unwrap();
        let _so = rocq_compile(
            lib_dir,
            step_dir,
            cluster_dir,
            proof_dir,
            &proof_dir.join(fname),
        );
    }
    let imports: Vec<&str> = case.checks.iter().map(|(m, _)| *m).collect();
    let qualified: Vec<String> = case
        .checks
        .iter()
        .map(|(m, t)| format!("{m}.{t}"))
        .collect();
    let qualified_refs: Vec<&str> = qualified.iter().map(String::as_str).collect();
    assert_closed(
        lib_dir,
        step_dir,
        cluster_dir,
        proof_dir,
        &imports,
        &qualified_refs,
    );
}

fn verify_covering_case(
    lib_dir: &Path,
    step_dir: &Path,
    cluster_dir: &Path,
    work: &Path,
    case: &CoveringCase,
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
    let covering = emit_covering(&spec, &cluster, &shape, &domains, &schema, &core_list).unwrap();

    let covers_text = covering.files().get("Covers.v").unwrap();
    assert!(
        !covers_text.contains("0 <= q <= 2"),
        "{} Covers.v baked instance bound:\n{covers_text}",
        case.label
    );

    let case_dir = work.join(case.label);
    let proof_dir = case_dir.join("proof");
    let hand_dir = case_dir.join("rocq/cluster/hand");
    std::fs::create_dir_all(&proof_dir).unwrap();
    std::fs::create_dir_all(&hand_dir).unwrap();
    let hand_file = hand_dir.join("Covered_OutcomeChosen.v");
    std::fs::write(&hand_file, "(* hand proof sentinel *)\n").unwrap();

    write_covering_to_dir(&case_dir, &covering).unwrap();
    check_covering_on_disk(&case_dir, &covering).unwrap();
    assert_eq!(
        std::fs::read_to_string(&hand_file).unwrap(),
        "(* hand proof sentinel *)\n"
    );

    compile_and_check_covering(
        lib_dir,
        step_dir,
        cluster_dir,
        &case_dir,
        &proof_dir,
        case,
        &covering,
    );
}

#[test]
fn test_covering_emit_compiles_four_specs_and_preserves_hand() {
    if !crate::utils_tests::has_rocq("test_covering_emit_compiles_four_specs_and_preserves_hand") {
        return;
    }
    let root = repo_root();
    let work = root.join("target/tmp/ultrastate_rust_covering_emit");
    let _rm = std::fs::remove_dir_all(&work);
    let (lib_dir, step_dir, cluster_dir) = compile_shared(&work);

    let counter_rocq = work.join("counter_src/rocq");
    copy_rocq_dir_with_still(
        &root.join("conformance/fixtures/rocq/counter/rocq"),
        &counter_rocq,
        COUNTER_STILL_X,
    );
    let vsr_rocq = work.join("vsr_src/rocq");
    copy_rocq_dir_with_still(&root.join("examples/vsr/rocq"), &vsr_rocq, VSR_STILL_X);

    for case in covering_cases(&root, counter_rocq, vsr_rocq) {
        verify_covering_case(&lib_dir, &step_dir, &cluster_dir, &work, &case);
    }
}

fn assert_covering_refused(folder: &Path, core_txt: &str, expected: &[&str]) {
    let cl = CoreList::parse(core_txt).unwrap();
    let tool = RocqTool::find(folder, None, None).unwrap();
    let (spec, cluster) = RocqReader::new(tool)
        .read_with_cluster(folder, &cl)
        .unwrap();
    let shape = CoreShape::validate(&spec).unwrap();
    let domains = CoreDomains::analyze(&spec, &shape, &cl).unwrap();
    let err = ClusterSchema::analyze(&spec, &cluster.unwrap(), &shape, &domains, &cl).unwrap_err();
    let msg = err.to_string();
    assert!(
        expected.iter().any(|needle| msg.contains(needle)),
        "expected one of {expected:?}, got: {msg}"
    );
}

#[test]
fn test_covering_emit_refusals() {
    if !crate::utils_tests::has_rocq("test_covering_emit_refusals") {
        return;
    }
    let root = repo_root();
    let counter = root.join("conformance/fixtures/rocq/counter/rocq");
    let vsr = root.join("examples/vsr/rocq");
    let lease = root.join("conformance/fixtures/rocq/lease/rocq");

    // 1. still invariant refused
    assert_covering_refused(
        &vsr,
        "crate vsr_core\ncluster VsrCluster\nsearch covering\ncovered CommitInLog\nstill invariant VsrInv\ninstance mkConstants 3 1 1 1 1 1 2 true false\n",
        &["still invariant"],
    );
    // 2. missing still line refused
    assert_covering_refused(
        &counter,
        "crate counter_core\ncluster CounterCluster\nset full\nsearch covering\ncovered FullIsFull\ninstance mkConstants 2 2\n",
        &["still"],
    );
    // 3. missing <P>_explored refused
    assert_covering_refused(
        &counter,
        "crate counter_core\ncluster CounterCluster\nset full\nsearch covering\ncovered HeardOfFull\nstill computed\ninstance mkConstants 2 2\n",
        &["HeardOfFull"],
    );
    // 4. single machine refused
    assert_covering_refused(
        &lease,
        "crate lease_core\ncluster LeaseCluster\nsearch covering\nstill proved\ninstance mkConstants 2 10 3 100\n",
        &["StateX", "single machine", "cluster"],
    );
}
