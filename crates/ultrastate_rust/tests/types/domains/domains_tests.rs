// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::path::{Path, PathBuf};

use ultrastate_rust::{
    CoreDomains, CoreList, CoreShape, FieldDomain, IntWidth, RocqReader, RocqTool, SetWidth,
};

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .to_path_buf()
}

fn analyze_fixture(rel: &str, core_txt: &str) -> CoreDomains {
    let folder = repo_root().join(rel);
    let core = CoreList::parse(core_txt).unwrap();
    let tool = RocqTool::find(&folder, None, None).unwrap();
    let spec = RocqReader::new(tool).read_spec(&folder, &core).unwrap();
    let shape = CoreShape::validate(&spec).unwrap();
    CoreDomains::analyze(&spec, &shape, &core).unwrap()
}

fn temp_spec_dir(name: &str, spec_text: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join("ultrastate_rust_domains_tests")
        .join(name);
    let _gone = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("Spec.v"), spec_text).unwrap();
    dir
}

#[test]
fn test_domains_for_lease_timers_counter_and_paxos_single() {
    if !crate::utils_tests::has_rocq("test_domains_for_lease_timers_counter_and_paxos_single") {
        return;
    }
    let lease = analyze_fixture(
        "conformance/fixtures/rocq/lease/rocq",
        "crate lease_core\ninstance mkConstants 2 10 3 100\n",
    );
    assert_eq!(lease.int_width(), IntWidth::I8);
    assert_eq!(lease.set_width(), None);
    assert_eq!(lease.max_out_len(), 1);
    assert!(lease.init_param_domain().is_none());

    let timers = analyze_fixture(
        "conformance/fixtures/rocq/timers/rocq",
        "crate timers_core\ninstance mkConstants 2 3\n",
    );
    assert_eq!(timers.int_width(), IntWidth::I8);
    assert_eq!(timers.max_out_len(), 1);

    let counter = analyze_fixture(
        "conformance/fixtures/rocq/counter/rocq",
        "crate counter_core\ninstance mkConstants 3 2\n",
    );
    assert_eq!(counter.int_width(), IntWidth::I8);
    assert_eq!(counter.max_out_len(), 1);
    assert_eq!(
        counter.init_param_domain(),
        Some(&FieldDomain::IntRange {
            lo: 0,
            hi: 2,
            extra: None
        })
    );
    let heard = &counter.record_fields("Node").unwrap()[2];
    assert_eq!(heard.0, "heard");
    assert_eq!(
        heard.1,
        FieldDomain::IntRange {
            lo: 0,
            hi: 2,
            extra: Some(-1)
        }
    );
    assert!(counter.event_args("EvFull").is_some());

    let paxos = analyze_fixture(
        "examples/paxos/paxos_single/rocq",
        "crate paxos_single_core\ninstance mkConstants 3 1 1 false\n",
    );
    assert_eq!(paxos.int_width(), IntWidth::I8);
    assert_eq!(paxos.set_width(), Some(SetWidth::U8));
    assert_eq!(paxos.max_out_len(), 1);
    assert_eq!(paxos.names().rust_field("Node", "lastTried"), "last_tried");
    assert_eq!(
        paxos.names().rocq_field("Node", "last_tried"),
        Some("lastTried")
    );
}

#[test]
fn test_offset_set_table_seq_and_multi_out_domains() {
    if !crate::utils_tests::has_rocq("test_offset_set_table_seq_and_multi_out_domains") {
        return;
    }
    let spec_v = "\
From Stdlib Require Import ZArith List Bool.
From UltraState Require Import Ranges Majority Update Finite Sequences Tables Cluster.
Import ListNotations.
Open Scope Z_scope.
Class Constants := mkConstants { N : Z }.
Record Node := mkNode {
  tbl : Z -> Z;
  seqf : list Z;
  bits : Z -> bool;
  mat : Z -> Z -> bool;
  tab : list Z }.
Inductive Event : Set := Emit.
Record NodeOut := mkOut { node : Node; out : list Node }.
Section S.
Context {C : Constants}.
Definition NodeOK (s : Node) : Prop :=
  (forall x, 1 <= x <= 3 -> 10 <= tbl s x <= 12) /\\
  len (seqf s) <= 2 /\\
  (forall x, In x (seqf s) -> 0 <= x <= 5) /\\
  SubsetOf (zr 2 5) (bits s) /\\
  (forall x, 1 <= x <= 2 -> forall y, Member N y -> mat s x y = true -> 0 <= y <= N - 1) /\\
  is_table 1 2 (tab s) /\\
  (forall x, In x (tab s) -> 0 <= x <= 4).
Definition EventOK (e : Event) : Prop := True.
Definition InitNode : Node := mkNode (fun _ => 10) [] (fun _ => false) (fun _ _ => false) [0; 0].
Definition Step (s : Node) (e : Event) : NodeOut :=
  mkOut s (map (fun _ => s) (zr 1 3)).
Definition Assumptions : Prop := 0 < N.
End S.
";
    let dir = temp_spec_dir("offset_table_seq", spec_v);
    let root = repo_root();
    let core = CoreList::parse("crate multi_core\ninstance mkConstants 3\n").unwrap();
    let tool = RocqTool::find(&dir, Some(&root), None).unwrap();
    let spec = RocqReader::new(tool).read_spec(&dir, &core).unwrap();
    let shape = CoreShape::validate(&spec).unwrap();
    let doms = CoreDomains::analyze(&spec, &shape, &core).unwrap();
    assert_eq!(doms.max_out_len(), 3);
    assert_eq!(doms.set_width(), Some(SetWidth::U8));
    let node_fields = doms.record_fields("Node").unwrap();
    assert!(matches!(
        &node_fields[0].1,
        FieldDomain::Fun { lo: 1, hi: 3, .. }
    ));
    assert!(matches!(
        &node_fields[1].1,
        FieldDomain::Seq { max_len: 2, .. }
    ));
    assert!(matches!(
        &node_fields[2].1,
        FieldDomain::Set { lo: 2, hi: 5 }
    ));
    assert_eq!(
        node_fields[3].1,
        FieldDomain::Set2D {
            outer_lo: 1,
            outer_hi: 2,
            inner_lo: 0,
            inner_hi: 2
        }
    );
    assert!(matches!(
        &node_fields[4].1,
        FieldDomain::Table { lo: 1, hi: 2, .. }
    ));
}

#[test]
fn test_unsized_field_and_keyword_collision_refused() {
    if !crate::utils_tests::has_rocq("test_unsized_field_and_keyword_collision_refused") {
        return;
    }
    let root = repo_root();
    let unsized_v = "\
From Stdlib Require Import ZArith List Bool.
From UltraState Require Import Ranges Majority Update Finite Cluster.
Import ListNotations.
Open Scope Z_scope.
Class Constants := mkConstants { N : Z }.
Record Node := mkNode { x : Z }.
Inductive Event : Set := Go.
Record NodeOut := mkOut { node : Node; out : list Node }.
Definition NodeOK (s : Node) : Prop := True.
Definition EventOK (e : Event) : Prop := True.
Definition InitNode : Node := mkNode 0.
Definition Step (s : Node) (e : Event) : NodeOut := mkOut s [].
Definition Assumptions {C : Constants} : Prop := True.
";
    let dir = temp_spec_dir("unsized", unsized_v);
    let core = CoreList::parse("crate u\ninstance mkConstants 1\n").unwrap();
    let tool = RocqTool::find(&dir, Some(&root), None).unwrap();
    let spec = RocqReader::new(tool).read_spec(&dir, &core).unwrap();
    let shape = CoreShape::validate(&spec).unwrap();
    let err = CoreDomains::analyze(&spec, &shape, &core).unwrap_err();
    assert!(
        err.to_string()
            .contains("the field `x` has no domain: the type is unsized"),
        "{err}"
    );

    let kw_v = unsized_v
        .replace("{ x : Z }", "{ type : Z }")
        .replace("True.", "0 <= type s <= 1.")
        .replace(
            "EventOK (e : Event) : Prop := 0 <= type s <= 1.",
            "EventOK (e : Event) : Prop := True.",
        )
        .replace(
            "Assumptions {C : Constants} : Prop := 0 <= type s <= 1.",
            "Assumptions {C : Constants} : Prop := True.",
        );
    let kw_dir = temp_spec_dir("keyword", &kw_v);
    let kw_tool = RocqTool::find(&kw_dir, Some(&root), None).unwrap();
    let kw_spec = RocqReader::new(kw_tool)
        .read_spec_unchecked(&kw_dir)
        .unwrap();
    let kw_shape = CoreShape::validate(&kw_spec).unwrap();
    let kw_err = CoreDomains::analyze(&kw_spec, &kw_shape, &core).unwrap_err();
    assert!(kw_err.to_string().contains("Rust keyword"), "{kw_err}");
}

#[test]
fn test_opt_record_and_domain_refusals() {
    if !crate::utils_tests::has_rocq("test_opt_record_and_domain_refusals") {
        return;
    }
    let root = repo_root();
    let opt_v = "\
From Stdlib Require Import ZArith List Bool.
From UltraState Require Import Ranges Majority Update Finite Cluster.
Import ListNotations.
Open Scope Z_scope.
Class Constants := mkConstants { N : Z }.
Record Entry := mkEntry { valid : bool; val : Z }.
Definition NoEntry : Entry := mkEntry false 0.
Definition EntryOK {C : Constants} (a : Entry) : Prop :=
  (valid a = true -> 0 <= val a <= N) /\\ (valid a = false -> a = NoEntry).
Record Node := mkNode { ent : Entry }.
Inductive Event : Set := Go.
Record NodeOut := mkOut { node : Node; out : list Node }.
Definition NodeOK {C : Constants} (s : Node) : Prop := EntryOK (ent s).
Definition EventOK (e : Event) : Prop := True.
Definition InitNode : Node := mkNode NoEntry.
Definition Step (s : Node) (e : Event) : NodeOut := mkOut s [].
Definition Assumptions {C : Constants} : Prop := 0 <= N.
";
    let opt_dir = temp_spec_dir("opt_record", opt_v);
    let opt_core = CoreList::parse("crate opt_c\ninstance mkConstants 3\n").unwrap();
    let opt_tool = RocqTool::find(&opt_dir, Some(&root), None).unwrap();
    let opt_spec = RocqReader::new(opt_tool)
        .read_spec(&opt_dir, &opt_core)
        .unwrap();
    let opt_shape = CoreShape::validate(&opt_spec).unwrap();
    let opt_doms = CoreDomains::analyze(&opt_spec, &opt_shape, &opt_core).unwrap();
    assert!(matches!(
        opt_doms.opt_record("Entry"),
        Some(FieldDomain::OptRecord { flag, absent_const, .. }) if flag == "valid" && absent_const == "NoEntry"
    ));
    assert!(opt_doms
        .record_fields("Entry")
        .unwrap()
        .iter()
        .all(|(k, _)| k != "__opt_record__"));

    let big_set_v = "\
From Stdlib Require Import ZArith List Bool.
From UltraState Require Import Ranges Majority Update Finite Cluster.
Import ListNotations.
Open Scope Z_scope.
Class Constants := mkConstants { N : Z }.
Record Node := mkNode { s : Z -> bool }.
Inductive Event : Set := Go.
Record NodeOut := mkOut { node : Node; out : list Node }.
Definition NodeOK (n : Node) : Prop := SubsetOf (zr 0 64) (s n).
Definition EventOK (e : Event) : Prop := True.
Definition InitNode : Node := mkNode (fun _ => false).
Definition Step (n : Node) (e : Event) : NodeOut := mkOut n [].
Definition Assumptions {C : Constants} : Prop := 0 <= N.
";
    let bs_dir = temp_spec_dir("big_set", big_set_v);
    let bs_tool = RocqTool::find(&bs_dir, Some(&root), None).unwrap();
    let bs_spec = RocqReader::new(bs_tool)
        .read_spec(&bs_dir, &opt_core)
        .unwrap();
    let bs_shape = CoreShape::validate(&bs_spec).unwrap();
    let bs_err = CoreDomains::analyze(&bs_spec, &bs_shape, &opt_core).unwrap_err();
    assert!(bs_err.to_string().contains("exceeds 64"), "{bs_err}");
}

#[test]
fn test_duplicate_domain_collision_and_i32_refusal() {
    if !crate::utils_tests::has_rocq("test_duplicate_domain_collision_and_i32_refusal") {
        return;
    }
    let root = repo_root();
    let core = CoreList::parse("crate d\ninstance mkConstants 3\n").unwrap();
    let dup_v = "\
From Stdlib Require Import ZArith List Bool.
From UltraState Require Import Ranges Majority Update Finite Cluster.
Import ListNotations.
Open Scope Z_scope.
Class Constants := mkConstants { N : Z }.
Record Node := mkNode { x : Z }.
Inductive Event : Set := Go.
Record NodeOut := mkOut { node : Node; out : list Node }.
Definition NodeOK {C : Constants} (s : Node) : Prop := 0 <= x s <= 2 /\\ Member N (x s).
Definition EventOK (e : Event) : Prop := True.
Definition InitNode : Node := mkNode 0.
Definition Step (s : Node) (e : Event) : NodeOut := mkOut s [].
Definition Assumptions {C : Constants} : Prop := 0 <= N.
";
    let dup_dir = temp_spec_dir("dup_dom", dup_v);
    let dup_tool = RocqTool::find(&dup_dir, Some(&root), None).unwrap();
    let dup_spec = RocqReader::new(dup_tool)
        .read_spec(&dup_dir, &core)
        .unwrap();
    let dup_shape = CoreShape::validate(&dup_spec).unwrap();
    let dup_err = CoreDomains::analyze(&dup_spec, &dup_shape, &core).unwrap_err();
    assert!(dup_err.to_string().contains("two domains"), "{dup_err}");

    let col_v = dup_v
        .replace("{ x : Z }", "{ aB : Z; a_b : Z }")
        .replace(
            "0 <= x s <= 2 /\\ Member N (x s)",
            "0 <= aB s <= 1 /\\ 0 <= a_b s <= 1",
        )
        .replace("mkNode 0", "mkNode 0 0");
    let col_dir = temp_spec_dir("name_col", &col_v);
    let col_tool = RocqTool::find(&col_dir, Some(&root), None).unwrap();
    let col_spec = RocqReader::new(col_tool)
        .read_spec(&col_dir, &core)
        .unwrap();
    let col_shape = CoreShape::validate(&col_spec).unwrap();
    let col_err = CoreDomains::analyze(&col_spec, &col_shape, &core).unwrap_err();
    assert!(col_err.to_string().contains("collides"), "{col_err}");

    let i32_v = dup_v.replace("0 <= x s <= 2 /\\ Member N (x s)", "0 <= x s <= 2147483648");
    let i32_dir = temp_spec_dir("past_i32", &i32_v);
    let i32_tool = RocqTool::find(&i32_dir, Some(&root), None).unwrap();
    let i32_spec = RocqReader::new(i32_tool)
        .read_spec(&i32_dir, &core)
        .unwrap();
    let i32_shape = CoreShape::validate(&i32_spec).unwrap();
    let i32_err = CoreDomains::analyze(&i32_spec, &i32_shape, &core).unwrap_err();
    assert!(i32_err.to_string().contains("past i32"), "{i32_err}");
}
