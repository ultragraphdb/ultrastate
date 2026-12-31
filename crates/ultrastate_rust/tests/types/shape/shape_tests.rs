// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::path::{Path, PathBuf};

use ultrastate_rust::{CoreList, CoreShape, RocqReader, RocqTool};

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .to_path_buf()
}

fn temp_spec_dir(name: &str, spec_text: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join("ultrastate_rust_shape_tests")
        .join(name);
    let _gone = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("Spec.v"), spec_text).unwrap();
    dir
}

fn validate_text(name: &str, spec_text: &str) -> Result<CoreShape, String> {
    let dir = temp_spec_dir(name, spec_text);
    let root = repo_root();
    let tool = RocqTool::find(&dir, Some(&root), None).unwrap();
    let spec = RocqReader::new(tool)
        .read_spec_unchecked(&dir)
        .map_err(|e| e.to_string())?;
    CoreShape::validate(&spec).map_err(|e| e.to_string())
}

const HEADER: &str = "\
From Stdlib Require Import ZArith List Bool.
From UltraState Require Import Ranges Majority Update Finite Cluster.
Import ListNotations.
Open Scope Z_scope.
";

#[test]
fn test_validate_four_real_specs() {
    if !crate::utils_tests::has_rocq("test_validate_four_real_specs") {
        return;
    }
    let root = repo_root();
    let specs = [
        (
            "conformance/fixtures/rocq/lease/rocq",
            "crate lease_core\ninstance mkConstants 2 10 3 100\n",
            false,
        ),
        (
            "conformance/fixtures/rocq/timers/rocq",
            "crate timers_core\ninstance mkConstants 2 3\n",
            false,
        ),
        (
            "conformance/fixtures/rocq/counter/rocq",
            "crate counter_core\ninstance mkConstants 3 2\n",
            true,
        ),
        (
            "examples/paxos/paxos_single/rocq",
            "crate paxos_single_core\ninstance mkConstants 3 1 1 false\n",
            true,
        ),
    ];
    for (rel, cfg, cluster) in specs {
        let folder = root.join(rel);
        let core = CoreList::parse(cfg).unwrap();
        let tool = RocqTool::find(&folder, None, None).unwrap();
        let spec = RocqReader::new(tool).read_spec(&folder, &core).unwrap();
        let shape = CoreShape::validate(&spec).unwrap();
        assert_eq!(shape.is_cluster(), cluster, "{rel}");
        assert_eq!(shape.step_event_param(), "e", "{rel}");
        assert!(shape.uses_constants_param(), "{rel}");
    }
}

#[test]
fn test_refuses_extra_step_param_and_extra_node_out_field() {
    if !crate::utils_tests::has_rocq("test_refuses_extra_step_param_and_extra_node_out_field") {
        return;
    }
    let var_spec = format!(
        "{HEADER}\
Class Constants := mkConstants {{ N : Z }}.
Record Node := mkNode {{ x : Z }}.
Inductive Event : Set := Go.
Record NodeOut := mkOut {{ node : Node; out : list Node }}.
Section S.
Variable bias : Z.
Definition NodeOK (s : Node) : Prop := 0 <= x s <= 1.
Definition EventOK (e : Event) : Prop := True.
Definition InitNode : Node := mkNode 0.
Definition Step (s : Node) (e : Event) : NodeOut := mkOut (mkNode (x s + bias)) [].
Definition Assumptions : Prop := True.
End S.
"
    );
    let err = validate_text("extra_param", &var_spec).unwrap_err();
    assert!(
        err.contains("Step: the parameter `bias` is one too many"),
        "{err}"
    );

    let extra_out = format!(
        "{HEADER}\
Class Constants := mkConstants {{ N : Z }}.
Record Node := mkNode {{ x : Z }}.
Inductive Event : Set := Go.
Record NodeOut := mkOut {{ node : Node; out : list Node; tag : Z }}.
Definition NodeOK (s : Node) : Prop := 0 <= x s <= 1.
Definition EventOK (e : Event) : Prop := True.
Definition InitNode : Node := mkNode 0.
Definition Step (s : Node) (e : Event) : NodeOut := mkOut s [] 0.
Definition Assumptions : Prop := True.
"
    );
    let out_err = validate_text("extra_out", &extra_out).unwrap_err();
    assert!(
        out_err.contains("the field `tag` is one too many"),
        "{out_err}"
    );
}

#[test]
fn test_refuses_all_unsupported_rocq_constructs() {
    if !crate::utils_tests::has_rocq("test_refuses_all_unsupported_rocq_constructs") {
        return;
    }
    let base_ok = "\
Class Constants := mkConstants { N : Z }.
Inductive Event : Set := Go.
Record NodeOut := mkOut { node : Node; out : list Node }.
Definition NodeOK (s : Node) : Prop := 0 <= x s <= 1.
Definition EventOK (e : Event) : Prop := True.
Definition InitNode : Node := mkNode 0.
Definition Assumptions : Prop := True.
";

    let z_max = format!(
        "{HEADER}Record Node := mkNode {{ x : Z }}.\n{base_ok}\
Definition Step (s : Node) (e : Event) : NodeOut := mkOut (mkNode (Z.max (x s) 0)) [].\n"
    );
    let err_z_max = validate_text("z_max", &z_max).unwrap_err();
    assert!(
        err_z_max.contains("`Stdlib.ZArith.BinInt.Z.max` has no Rust counterpart"),
        "{err_z_max}"
    );

    let nat_field = format!(
        "{HEADER}Record Node := mkNode {{ x : nat }}.\n\
Class Constants := mkConstants {{ N : Z }}.\n\
Inductive Event : Set := Go.\n\
Record NodeOut := mkOut {{ node : Node; out : list Node }}.\n\
Definition NodeOK (s : Node) : Prop := True.\n\
Definition EventOK (e : Event) : Prop := True.\n\
Definition InitNode : Node := mkNode O.\n\
Definition Step (s : Node) (e : Event) : NodeOut := mkOut s [].\n\
Definition Assumptions : Prop := True.\n"
    );
    let err_nat = validate_text("nat_type", &nat_field).unwrap_err();
    assert!(
        err_nat.contains("the type `nat` has no Rust counterpart"),
        "{err_nat}"
    );
}

#[test]
fn test_refuses_dep_match_bigint_and_missing_of_message() {
    if !crate::utils_tests::has_rocq("test_refuses_dep_match_bigint_and_missing_of_message") {
        return;
    }
    let base_ok = "\
Class Constants := mkConstants { N : Z }.
Inductive Event : Set := Go.
Record NodeOut := mkOut { node : Node; out : list Node }.
Definition NodeOK (s : Node) : Prop := 0 <= x s <= 1.
Definition EventOK (e : Event) : Prop := True.
Definition InitNode : Node := mkNode 0.
Definition Assumptions : Prop := True.
";

    let dep_match = format!(
        "{HEADER}Record Node := mkNode {{ x : Z }}.\n{base_ok}\
Definition Step (s : Node) (e : Event) : NodeOut :=
  match true as b return (if b then NodeOut else Z) with true => mkOut s [] | false => 0 end.\n"
    );
    let err_dep = validate_text("dep_match", &dep_match).unwrap_err();
    assert!(
        err_dep.contains("a `match` with `as` has no Rust counterpart"),
        "{err_dep}"
    );

    let big_int = format!(
        "{HEADER}Record Node := mkNode {{ x : Z }}.\n{base_ok}\
Definition Step (s : Node) (e : Event) : NodeOut := mkOut (mkNode 99999999999999999999) [].\n"
    );
    let err_big = validate_text("big_int", &big_int).unwrap_err();
    assert!(
        err_big.contains("a numeral past 64 bits has no Rust counterpart"),
        "{err_big}"
    );

    let prop_in_step = format!(
        "{HEADER}Record Node := mkNode {{ x : Z }}.\n{base_ok}\
Definition P : Prop := True.\n\
Definition Step (s : Node) (e : Event) : NodeOut := mkOut s [].\n"
    );
    assert!(validate_text("prop_unused", &prop_in_step).is_ok());

    let missing_of_msg = format!(
        "{HEADER}\
Class Constants := mkConstants {{ N : Z }}.\n\
Record Node := mkNode {{ x : Z }}.\n\
Inductive Message := Ping (to : Z).\n\
Inductive Event := Tick | EvPing (to : Z).\n\
Record NodeOut := mkOut {{ node : Node; out : list Message }}.\n\
Definition NodeOK (s : Node) : Prop := 0 <= x s <= 1.\n\
Definition MessageOK (m : Message) : Prop := match m with Ping t => 0 <= t <= 1 end.\n\
Definition LocalEventOK (e : Event) : Prop := match e with Tick => True | _ => False end.\n\
Definition InitNode : Node := mkNode 0.\n\
Definition Step (s : Node) (e : Event) : NodeOut := mkOut s [].\n\
Definition Assumptions : Prop := True.\n"
    );
    let err_of_msg = validate_text("missing_of_msg", &missing_of_msg).unwrap_err();
    assert!(err_of_msg.contains("of_message"), "{err_of_msg}");
}

#[test]
fn test_refuses_recursive_param_coind_applied_and_prop_in_step() {
    if !crate::utils_tests::has_rocq("test_refuses_recursive_param_coind_applied_and_prop_in_step")
    {
        return;
    }
    let rec_v = format!(
        "{HEADER}\
Class Constants := mkConstants {{ N : Z }}.\n\
Inductive Bad : Set := Leaf | Cons (next : Bad).\n\
Record Node := mkNode {{ b : Bad }}.\n\
Inductive Event : Set := Go.\n\
Record NodeOut := mkOut {{ node : Node; out : list Node }}.\n\
Definition NodeOK (s : Node) : Prop := True.\n\
Definition EventOK (e : Event) : Prop := True.\n\
Definition InitNode : Node := mkNode Leaf.\n\
Definition Step (s : Node) (e : Event) : NodeOut := mkOut s [].\n\
Definition Assumptions : Prop := True.\n"
    );
    assert!(validate_text("rec_ind", &rec_v)
        .unwrap_err()
        .contains("recursive type"));

    let param_v = format!(
        "{HEADER}\
Class Constants := mkConstants {{ N : Z }}.\n\
Record Wrap (A : Set) := mkWrap {{ val : A }}.\n\
Record Node := mkNode {{ w : Wrap Z }}.\n\
Inductive Event : Set := Go.\n\
Record NodeOut := mkOut {{ node : Node; out : list Node }}.\n\
Definition NodeOK (s : Node) : Prop := True.\n\
Definition EventOK (e : Event) : Prop := True.\n\
Definition InitNode : Node := mkNode (mkWrap Z 0).\n\
Definition Step (s : Node) (e : Event) : NodeOut := mkOut s [].\n\
Definition Assumptions : Prop := True.\n"
    );
    assert!(validate_text("param_rec", &param_v)
        .unwrap_err()
        .contains("parameters"));

    let coind_v = format!(
        "{HEADER}\
Class Constants := mkConstants {{ N : Z }}.\n\
CoInductive Stream : Set := SCons : Z -> Stream -> Stream.\n\
Record Node := mkNode {{ x : Stream }}.\n\
Inductive Event : Set := Go.\n\
Record NodeOut := mkOut {{ node : Node; out : list Node }}.\n\
Definition NodeOK (s : Node) : Prop := True.\n\
Definition EventOK (e : Event) : Prop := True.\n\
Definition InitNode (s : Stream) : Node := mkNode s.\n\
Definition Step (s : Node) (e : Event) : NodeOut := mkOut s [].\n\
Definition Assumptions : Prop := True.\n"
    );
    let coind_err = validate_text("coind", &coind_v).unwrap_err();
    assert!(coind_err.contains("CoInductive"), "{coind_err}");

    let opt_v = format!(
        "{HEADER}\
Class Constants := mkConstants {{ N : Z }}.\n\
Record Node := mkNode {{ x : option Z }}.\n\
Inductive Event : Set := Go.\n\
Record NodeOut := mkOut {{ node : Node; out : list Node }}.\n\
Definition NodeOK (s : Node) : Prop := True.\n\
Definition EventOK (e : Event) : Prop := True.\n\
Definition InitNode : Node := mkNode None.\n\
Definition Step (s : Node) (e : Event) : NodeOut := mkOut s [].\n\
Definition Assumptions : Prop := True.\n"
    );
    assert!(validate_text("option_type", &opt_v)
        .unwrap_err()
        .contains("the type `option`"));
}

#[test]
fn test_refuses_prod_applied_fun_and_prop_in_step() {
    if !crate::utils_tests::has_rocq("test_refuses_prod_applied_fun_and_prop_in_step") {
        return;
    }
    let prod_v = format!(
        "{HEADER}\
Class Constants := mkConstants {{ N : Z }}.\n\
Record Node := mkNode {{ x : Z * Z }}.\n\
Inductive Event : Set := Go.\n\
Record NodeOut := mkOut {{ node : Node; out : list Node }}.\n\
Definition NodeOK (s : Node) : Prop := True.\n\
Definition EventOK (e : Event) : Prop := True.\n\
Definition InitNode : Node := mkNode (0, 0).\n\
Definition Step (s : Node) (e : Event) : NodeOut := mkOut s [].\n\
Definition Assumptions : Prop := True.\n"
    );
    assert!(validate_text("prod_type", &prod_v)
        .unwrap_err()
        .contains("the type `prod`"));

    let prop_step_v = format!(
        "{HEADER}\
Class Constants := mkConstants {{ N : Z }}.\n\
Record Node := mkNode {{ x : Z }}.\n\
Inductive Event : Set := Go.\n\
Record NodeOut := mkOut {{ node : Node; out : list Node }}.\n\
Definition NodeOK (s : Node) : Prop := 0 <= x s <= 1.\n\
Definition EventOK (e : Event) : Prop := True.\n\
Definition InitNode : Node := mkNode 0.\n\
Definition Step (s : Node) (e : Event) : NodeOut := let _p := (0 <= 1) in mkOut s [].\n\
Definition Assumptions : Prop := True.\n"
    );
    assert!(validate_text("prop_step", &prop_step_v)
        .unwrap_err()
        .contains("a proposition has no Rust counterpart"));

    let prop_helper_v = format!(
        "{HEADER}\
Class Constants := mkConstants {{ N : Z }}.\n\
Record Node := mkNode {{ x : Z }}.\n\
Inductive Event : Set := Go.\n\
Record NodeOut := mkOut {{ node : Node; out : list Node }}.\n\
Definition P : Prop := True.\n\
Definition NodeOK (s : Node) : Prop := 0 <= x s <= 1.\n\
Definition EventOK (e : Event) : Prop := True.\n\
Definition InitNode : Node := mkNode 0.\n\
Definition Step (s : Node) (e : Event) : NodeOut := let _p := P in mkOut s [].\n\
Definition Assumptions : Prop := True.\n"
    );
    assert!(validate_text("prop_helper", &prop_helper_v)
        .unwrap_err()
        .contains("a proposition has no Rust counterpart"));

    let bad_of_msg_v = format!(
        "{HEADER}\
Class Constants := mkConstants {{ N : Z }}.\n\
Record Node := mkNode {{ x : Z }}.\n\
Inductive Message := Pair (a : Z) (b : Z).\n\
Inductive Event := Tick | EvPair (a : Z) (b : Z).\n\
Definition of_message (m : Message) : Event := match m with Pair a b => EvPair b a end.\n\
Record NodeOut := mkOut {{ node : Node; out : list Message }}.\n\
Definition NodeOK (s : Node) : Prop := 0 <= x s <= 1.\n\
Definition MessageOK (m : Message) : Prop := match m with Pair a b => 0 <= a <= 1 /\\ 0 <= b <= 1 end.\n\
Definition LocalEventOK (e : Event) : Prop := match e with Tick => True | _ => False end.\n\
Definition InitNode : Node := mkNode 0.\n\
Definition Step (s : Node) (e : Event) : NodeOut := mkOut s [].\n\
Definition Assumptions : Prop := True.\n"
    );
    assert!(validate_text("bad_of_msg", &bad_of_msg_v)
        .unwrap_err()
        .contains("in order"));
}
