// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::path::{Path, PathBuf};

use ultrastate_rust::{AstTerm, CoreList, PrintedDef, RocqReader, RocqTool};

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .to_path_buf()
}

fn reader(rocq_folder: &Path) -> RocqReader {
    let tool = RocqTool::find(rocq_folder, None, None).unwrap();
    RocqReader::new(tool)
}

fn temp_spec_dir(name: &str, spec_text: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join("ultrastate_rust_reader_tests")
        .join(name);
    let _gone = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("Spec.v"), spec_text).unwrap();
    dir
}

#[test]
fn test_read_lease_timers_counter_and_paxos_single() {
    if !crate::utils_tests::has_rocq("test_read_lease_timers_counter_and_paxos_single") {
        return;
    }
    let root = repo_root();
    let cases = [
        (
            "conformance/fixtures/rocq/lease/rocq",
            "crate lease_core\ninstance mkConstants 2 10 3 100\n",
            "EventOK",
        ),
        (
            "conformance/fixtures/rocq/timers/rocq",
            "crate timers_core\ninstance mkConstants 2 3\n",
            "EventOK",
        ),
        (
            "conformance/fixtures/rocq/counter/rocq",
            "crate counter_core\ninstance mkConstants 3 2\n",
            "of_message",
        ),
        (
            "examples/paxos/paxos_single/rocq",
            "crate paxos_single_core\ninstance mkConstants 3 1 1 false\n",
            "of_message",
        ),
    ];
    for (rel, core_txt, expected_item) in cases {
        let folder = root.join(rel);
        let core = CoreList::parse(core_txt).unwrap();
        let spec = reader(&folder).read_spec(&folder, &core).unwrap();
        assert!(spec.get("Node").is_some(), "{rel}");
        assert!(spec.get("Step").is_some(), "{rel}");
        assert!(spec.get("Assumptions").is_some(), "{rel}");
        assert!(spec.get(expected_item).is_some(), "{rel}: {expected_item}");
        // State, Init, Take, Next, and properties must never be loaded.
        assert!(spec.get("State").is_none(), "{rel}");
        assert!(spec.get("Next").is_none(), "{rel}");
        if rel.contains("timers") {
            let Some(PrintedDef::Inductive(ev)) = spec.get("Event") else {
                panic!("expected Event inductive for timers");
            };
            let arm = ev.variants().iter().find(|v| v.name() == "Arm").unwrap();
            let names: Vec<&str> = arm.params().iter().map(|p| p.name()).collect();
            assert_eq!(names, vec!["slot", "time"]);
        }
    }
}

#[test]
fn test_false_assumptions_refused() {
    if !crate::utils_tests::has_rocq("test_false_assumptions_refused") {
        return;
    }
    let folder = repo_root().join("conformance/fixtures/rocq/lease/rocq");
    let bad = CoreList::parse("crate lease_core\ninstance mkConstants 0 10 3 100\n").unwrap();
    let err = reader(&folder).read_spec(&folder, &bad).unwrap_err();
    assert!(err.to_string().contains("Assumptions"), "{err}");
}

#[test]
fn test_section_let_type_ascription_and_state_with_prod_ignored() {
    if !crate::utils_tests::has_rocq("test_section_let_type_ascription_and_state_with_prod_ignored")
    {
        return;
    }
    let spec_v = "\
From Stdlib Require Import ZArith List Bool.
Import ListNotations.
Open Scope Z_scope.
Class Constants := mkConstants { Lim : Z }.
Record Node := mkNode { x : Z }.
Record Grant := mkGrant { v : Z }.
Inductive Event := SetX (n : Z).
Record NodeOut := mkOut { node : Node; out : list Grant }.
Section S.
Context {C : Constants}.
Let bias : Z := 5.
Definition NodeOK (s : Node) : Prop := 0 <= x s <= Lim.
Definition GrantOK (g : Grant) : Prop := 0 <= v g <= Lim.
Definition EventOK (e : Event) : Prop := match e with SetX n => 0 <= n <= Lim end.
Definition InitNode : Node := mkNode 0.
Definition Step (s : Node) (e : Event) : NodeOut :=
  match e with SetX n => mkOut (mkNode ((n + bias - bias : Z))) [] end.
Definition Assumptions : Prop := 0 <= Lim.
End S.
Record State := mkState { st_node : Node; pairs : Z -> Z * Z -> Prop }.
";
    let dir = temp_spec_dir("section_let", spec_v);
    let root = repo_root();
    let tool = RocqTool::find(&dir, Some(&root), None).unwrap();
    let core = CoreList::parse("crate t\ninstance mkConstants 4\n").unwrap();
    let spec = RocqReader::new(tool).read_spec(&dir, &core).unwrap();
    assert!(spec.get("State").is_none());
    let Some(PrintedDef::Definition { body, .. }) = spec.get("Step") else {
        panic!("expected Step definition");
    };
    assert!(
        matches!(body, AstTerm::Let { name, .. } if name == "bias"),
        "expected leading section Let `bias`, got {body:?}"
    );
    let Some(PrintedDef::Inductive(ev)) = spec.get("Event") else {
        panic!("expected Event inductive");
    };
    assert_eq!(ev.variants()[0].params()[0].name(), "n");
}

#[test]
fn test_at_match_multi_binders_binary_z_and_transitive_assumptions() {
    if !crate::utils_tests::has_rocq(
        "test_at_match_multi_binders_binary_z_and_transitive_assumptions",
    ) {
        return;
    }
    let spec_v = "\
From Stdlib Require Import ZArith List Bool.
Import ListNotations.
Open Scope Z_scope.
Class Constants := mkConstants { Lim : Z }.
Definition A_Low (x : Z) : Prop := x = 1 \\/ x = 4.
Definition B_Wrap (x : Z) : Prop := A_Low x.
Definition Assumptions {C : Constants} : Prop := B_Wrap Lim.
Definition Step (a b : bool) (l : list Z) : Z :=
  match l with
  | [] => (-9223372036854775808)%Z
  | h :: _ => if andb a b then h else 9223372036854775809%Z
  end.
";
    let dir = temp_spec_dir("at_match_multi_z", spec_v);
    let root = repo_root();
    let tool = RocqTool::find(&dir, Some(&root), None).unwrap();
    let core = CoreList::parse("crate t\ninstance mkConstants 4\n").unwrap();
    let spec = RocqReader::new(tool).read_spec(&dir, &core).unwrap();
    let Some(PrintedDef::Definition { body, .. }) = spec.get("Step") else {
        panic!("expected Step");
    };
    let AstTerm::Fun { binders, .. } = body else {
        panic!("expected Fun, got {body:?}");
    };
    assert_eq!(binders[0].name(), "a");
    assert_eq!(
        binders[0].ty(),
        &AstTerm::Ident("Corelib.Init.Datatypes.bool".to_owned())
    );
    assert_eq!(binders[1].name(), "b");
    assert_eq!(
        binders[1].ty(),
        &AstTerm::Ident("Corelib.Init.Datatypes.bool".to_owned())
    );
    let debug = format!("{body:?}");
    assert!(debug.contains("Int(-9223372036854775808)"), "{debug}");
    assert!(debug.contains("BigInt(\"9223372036854775809\")"), "{debug}");
}

#[test]
fn test_fix_coinductive_and_mutual_inductive_handling() {
    if !crate::utils_tests::has_rocq("test_fix_coinductive_and_mutual_inductive_handling") {
        return;
    }
    let root = repo_root();

    let fix_v = "\
From Stdlib Require Import ZArith.
Fixpoint Step (n : nat) : nat := match n with O => O | S m => Step m end.
";
    let fix_dir = temp_spec_dir("fix_def", fix_v);
    let fix_tool = RocqTool::find(&fix_dir, Some(&root), None).unwrap();
    let fix_err = RocqReader::new(fix_tool)
        .read_spec_unchecked(&fix_dir)
        .unwrap_err();
    assert!(
        fix_err
            .to_string()
            .contains("`fix` has no Rust counterpart"),
        "{fix_err}"
    );

    let mut_v = "\
Inductive Node : Set := mkA : Event -> Node
with Event : Set := mkB : Node -> Event.
";
    let mut_dir = temp_spec_dir("mutual_ind", mut_v);
    let mut_tool = RocqTool::find(&mut_dir, Some(&root), None).unwrap();
    let mut_err = RocqReader::new(mut_tool)
        .read_spec_unchecked(&mut_dir)
        .unwrap_err();
    assert!(
        mut_err.to_string().contains("mutual inductive"),
        "{mut_err}"
    );
}

#[test]
fn test_opaque_and_axiom_definitions_refused() {
    if !crate::utils_tests::has_rocq("test_opaque_and_axiom_definitions_refused") {
        return;
    }
    let opaque_v = "\
From Stdlib Require Import ZArith.
Open Scope Z_scope.
Definition InitNode : Z. Proof. exact 0. Qed.
";
    let opaque_dir = temp_spec_dir("opaque_def", opaque_v);
    let root = repo_root();
    let tool = RocqTool::find(&opaque_dir, Some(&root), None).unwrap();
    let err = RocqReader::new(tool)
        .read_spec_unchecked(&opaque_dir)
        .unwrap_err();
    assert!(
        err.to_string()
            .contains("an opaque definition has no Rust counterpart"),
        "{err}"
    );

    let axiom_v = "\
From Stdlib Require Import ZArith.
Parameter InitNode : Z.
";
    let axiom_dir = temp_spec_dir("axiom_def", axiom_v);
    let axiom_tool = RocqTool::find(&axiom_dir, Some(&root), None).unwrap();
    let axiom_err = RocqReader::new(axiom_tool)
        .read_spec_unchecked(&axiom_dir)
        .unwrap_err();
    assert!(
        axiom_err
            .to_string()
            .contains("an axiom or a `Parameter` has no Rust counterpart"),
        "{axiom_err}"
    );
}

#[test]
fn test_dependent_match_as_parsed_with_has_as_flag() {
    if !crate::utils_tests::has_rocq("test_dependent_match_as_parsed_with_has_as_flag") {
        return;
    }
    let dep_v = "\
From Stdlib Require Import ZArith Bool.
Definition Step (b : bool) : if b then Z else bool :=
  match b as x return (if x then Z else bool) with true => 0%Z | false => true end.
";
    let dir = temp_spec_dir("dep_match", dep_v);
    let root = repo_root();
    let tool = RocqTool::find(&dir, Some(&root), None).unwrap();
    let spec = RocqReader::new(tool).read_spec_unchecked(&dir).unwrap();
    let Some(PrintedDef::Definition { body, .. }) = spec.get("Step") else {
        panic!("expected Step");
    };
    let AstTerm::Fun { body: inner, .. } = body else {
        panic!("expected Fun, got {body:?}");
    };
    assert!(
        matches!(inner.as_ref(), AstTerm::Match { has_as: true, .. }),
        "{inner:?}"
    );
}
