// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Pure-Rust unit tests for `printed_core`, `plan` contract extraction, `hand/` override rules,
//! and gate-owned probe text generation.

use crate::utils_tests::toy_core_gate::ToyCoreGate;

#[test]
fn single_machine_probes_state_before_loading_modules() {
    let toy = ToyCoreGate::new();
    let (proved, log) = toy.verify();
    assert!(proved.is_proved(), "{log}");

    let assumptions = toy.probe("Assumptions");
    assert!(assumptions.contains("From Proof Require Import Spec."));
    assert!(assumptions.contains("@Proof.Spec.Assumptions _gate_inst"));

    let names = toy.probe("Names");
    let stated_pos = names.find("Definition stated_node_eqb").unwrap();
    let import_pos = names.find("From Proof Require Import Names.").unwrap();
    assert!(stated_pos < import_pos);
    assert!(names.contains("UltraStep.Cover.same_eq _ _ _ Ho"));
    assert!(names.contains("UltraStep.Cover.cover_facts"));
    assert!(names.contains("destruct a, b; cbn in *; f_equal; assumption."));

    let closed = toy.probe("Step_closed");
    assert!(
        closed.find("Definition stated").unwrap()
            < closed.find("From Proof Require Step_closed.").unwrap()
    );

    let reads_tick = toy.probe("Step_reads_Tick");
    assert!(reads_tick.contains("Proof.Spec.now s = Proof.Spec.now t"));
    assert!(reads_tick.contains("UltraStep.Step.kept_or_same"));
    assert!(
        reads_tick.find("Definition stated").unwrap()
            < reads_tick
                .find("From Proof Require Step_reads_Tick.")
                .unwrap()
    );

    let cover_tick = toy.probe("Cover_Tick");
    assert!(cover_tick.contains("exists c c',"));
    assert!(cover_tick.contains("Proof.Spec.holder (fst c) <> Proof.Spec.holder (fst c')"));
    assert!(
        cover_tick.find("Definition stated").unwrap()
            < cover_tick.find("From Proof Require Cover_Tick.").unwrap()
    );

    let init = toy.probe("Init");
    assert!(init
        .contains("Close Scope Z_scope.\nEval vm_compute in (List.length Proof.Init.init_cases)."));

    let cases_tick = toy.probe("Cases_Tick");
    assert!(cases_tick
        .contains("Close Scope Z_scope.\nEval vm_compute in Proof.Cases_Tick.cases_Tick_count."));
}

#[test]
fn cluster_spec_with_fun1_set2d_and_cover1_singleton() {
    let mut toy = ToyCoreGate::new();
    toy.set_arms(&["Tick", "EvFull"]);
    toy.put(
        "fake/print_spec.out",
        "\
Record Node : Set := mkNode { due : Corelib.Numbers.BinNums.Z -> Corelib.Numbers.BinNums.Z;  mat : Corelib.Numbers.BinNums.Z -> Corelib.Numbers.BinNums.Z -> Corelib.Init.Datatypes.bool;  flag : Corelib.Numbers.BinNums.Z }.
Inductive Event : Set :=  Tick : Proof.Spec.Event | EvFull : Corelib.Numbers.BinNums.Z -> Proof.Spec.Event.
Record NodeOut : Set := mkOut { node : Proof.Spec.Node;  out : Corelib.Init.Datatypes.list Proof.Spec.Message }.
Proof.Spec.InitNode
     : Corelib.Numbers.BinNums.Z -> Proof.Spec.Node
Module Proof.Spec := Struct Record Constants : Set := mkConstants { N : Corelib.Numbers.BinNums.Z }. Definition LocalEventOK : Proof.Spec.Constants -> Proof.Spec.Event -> Prop. Definition MessageOK : Proof.Spec.Constants -> Proof.Spec.Message -> Prop. Definition of_message : Proof.Spec.Message -> Proof.Spec.Event. Definition NodeEq : Proof.Spec.Node -> Proof.Spec.Node -> Prop. Definition Assumptions : Proof.Spec.Constants -> Prop. End
",
    );
    toy.put(
        "fake/print_of_message.out",
        "of_message = fun m => match m with | Proof.Spec.Full a1 => Proof.Spec.EvFull a1 end\n",
    );
    toy.put(
        "files/lemmas/Domain_read.v",
        "Lemma Domain_read_Node : forall s, NodeOK s <-> (forall dx_0, 0 <= dx_0 <= 2 -> 0 <= due s dx_0 <= 5) /\\ (forall dx_0, 0 <= dx_0 <= 1 -> forall dy_0, mat s dx_0 dy_0 = true -> 0 <= dy_0 <= 1) /\\ 0 <= flag s <= 0.\nProof. Qed.\n",
    );
    toy.put(
        "files/lemmas/Step_reads_Tick.v",
        "Lemma Step_reads_Tick : forall (s t : Node), NodeOK s -> NodeOK t -> LocalEventOK Tick -> (forall x, 0 <= x <= 2 -> due s x = due t x) -> out (Step s Tick) = out (Step t Tick) /\\ (forall x, 0 <= x <= 2 -> due (node (Step s Tick)) x = due (node (Step t Tick)) x) /\\ (forall x, 0 <= x <= 1 -> forall y, 0 <= y <= 1 -> kept_or_same (mat s x y) (mat (node (Step s Tick)) x y) (mat t x y) (mat (node (Step t Tick)) x y)) /\\ kept_or_same (flag s) (flag (node (Step s Tick))) (flag t) (flag (node (Step t Tick))).\nProof. Qed.\n",
    );
    toy.put(
        "files/lemmas/Step_reads_EvFull.v",
        "Lemma Step_reads_EvFull : forall (s t : Node) (a_to : Z), NodeOK s -> NodeOK t -> MessageOK (Full a_to) -> flag s = flag t -> out (Step s (of_message (Full a_to))) = out (Step t (of_message (Full a_to))) /\\ (forall x, 0 <= x <= 2 -> kept_or_same (due s x) (due (node (Step s (of_message (Full a_to)))) x) (due t x) (due (node (Step t (of_message (Full a_to)))) x)) /\\ (forall x, 0 <= x <= 1 -> forall y, 0 <= y <= 1 -> kept_or_same (mat s x y) (mat (node (Step s (of_message (Full a_to)))) x y) (mat t x y) (mat (node (Step t (of_message (Full a_to)))) x y)) /\\ flag (node (Step s (of_message (Full a_to)))) = flag (node (Step t (of_message (Full a_to)))).\nProof. Qed.\n",
    );
    toy.put(
        "files/lemmas/Cover_Tick.v",
        "Lemma Cover_Tick : forall s, NodeOK s -> LocalEventOK Tick -> exists c c', In c (map fst Cases_Tick.cases_Tick) /\\ In c' (map fst Cases_Tick.cases_Tick) /\\ snd c = Tick /\\ (forall x, 0 <= x <= 2 -> due (fst c) x = due s x) /\\ snd c' = Tick /\\ (forall x, 0 <= x <= 2 -> due (fst c') x = due s x) /\\ (forall x, 0 <= x <= 1 -> forall y, 0 <= y <= 1 -> mat (fst c) x y <> mat (fst c') x y).\nProof. Qed.\n",
    );
    toy.put(
        "files/lemmas/Cover_EvFull.v",
        "Lemma Cover_EvFull : forall s a_to, NodeOK s -> MessageOK (Full a_to) -> exists c, In c (map fst Cases_EvFull.cases_EvFull) /\\ snd c = EvFull a_to /\\ flag (fst c) = flag s.\nProof. Qed.\n",
    );
    toy.put(
        "examples/demo/out/lease_core/src/lib.rs",
        "#![no_std]\n#![forbid(unsafe_code)]\nmod step;\npub struct Node { pub(crate) due: [i8; 3], pub(crate) mat: u8, pub(crate) flag: i8 }\npub enum Event { Tick, EvFull { to: i8 } }\npub struct NodeOut { pub(crate) node: Node, pub(crate) out: Option<i8> }\n",
    );
    toy.put(
        "examples/demo/out/lease_core/src/step.rs",
        "use crate::{Event, Node, NodeOut};\npub fn step(s: Node, e: Event) -> NodeOut { match e { Event::Tick => { let _ = s.due; NodeOut { node: s, out: None } } Event::EvFull { to } => { let _ = (s.flag, to); NodeOut { node: s, out: None } } } }\n",
    );
    let (proved, log) = toy.verify();
    assert!(proved.is_proved(), "{log}");

    let reads_ev = toy.probe("Step_reads_EvFull");
    assert!(reads_ev.contains("Proof.Spec.MessageOK (Proof.Spec.Full a0)"));
    assert!(reads_ev.contains("(Proof.Spec.of_message (Proof.Spec.Full a0))"));
    assert!(reads_ev.contains("0 <= x <= 1 -> forall y, 0 <= y <= 1"));

    let cover_ev = toy.probe("Cover_EvFull");
    assert!(cover_ev.contains("Proof.Spec.MessageOK (Proof.Spec.Full a0)"));
    assert!(cover_ev.contains("snd c = (Proof.Spec.EvFull a0)"));
    assert!(cover_ev.contains("Lemma unread_singleton_due"));
    assert!(cover_ev.contains("Lemma unread_singleton_mat"));

    let cover_tick = toy.probe("Cover_Tick");
    assert!(cover_tick.contains("Lemma unread_singleton_flag"));

    let names = toy.probe("Names");
    assert!(names.contains("Proof.Spec.NodeEq a b"));
    assert!(names.contains("UltraStep.Cover.cover_facts"));
    assert!(names.contains("unfold Proof.Spec.NodeEq, UltraState.Majority.Member; cbn;"));
    assert!(names.contains("UltraState.Ranges.zr_in x lo hi"));
    assert!(!names.contains("cbn in *"));

    let init = toy.probe("Init");
    assert!(init.contains("fun '(p, n) => Proof.Names.node_eqb (Proof.Spec.InitNode p) n"));
}

#[test]
fn hand_override_keeps_generated_statement_and_blocks_spec_override() {
    {
        let toy = ToyCoreGate::new();
        toy.put(
            "examples/demo/rocq/core/hand/Step_reads_Tick.v",
            "(* weakened hand override *)\nLemma Step_reads_Tick : True. Proof. exact I. Qed.\n",
        );
        let (proved, log) = toy.verify();
        assert!(proved.is_proved(), "{log}");
        // Probe still enforces the generated contract reading `now` (not `True`).
        let probe = toy.probe("Step_reads_Tick");
        assert!(probe.contains("Proof.Spec.now s = Proof.Spec.now t"));
    }
    {
        let toy = ToyCoreGate::new();
        toy.put("examples/demo/rocq/core/hand/Spec.v", "(* hijack *)\n");
        let err = toy.verify_result().unwrap_err().to_string();
        assert!(err.contains("cannot override"), "{err}");
    }
    {
        let toy = ToyCoreGate::new();
        toy.put("files/lemmas/spec.v", "(* case-colliding hijack *)\n");
        let err = toy.verify_result().unwrap_err().to_string();
        assert!(err.contains("cannot override"), "{err}");
    }
}

#[test]
fn refuses_shrunken_fun1_bounds_in_step_reads() {
    let mut toy = ToyCoreGate::new();
    toy.set_arms(&["Tick"]);
    toy.put(
        "fake/print_spec.out",
        "\
Record Node : Set := mkNode { due : Corelib.Numbers.BinNums.Z -> Corelib.Numbers.BinNums.Z }.
Inductive Event : Set :=  Tick : Proof.Spec.Event.
Record NodeOut : Set := mkOut { node : Proof.Spec.Node;  out : Corelib.Init.Datatypes.list Proof.Spec.Msg }.
Proof.Spec.InitNode
     : Proof.Spec.Node
Module Proof.Spec := Struct Record Constants : Set := mkConstants { N : Corelib.Numbers.BinNums.Z }. Definition EventOK : Proof.Spec.Constants -> Proof.Spec.Event -> Prop. Definition Assumptions : Proof.Spec.Constants -> Prop. End
",
    );
    toy.put(
        "files/lemmas/Domain_read.v",
        "Lemma Domain_read_Node : forall s, NodeOK s <-> (forall dx_0, 0 <= dx_0 <= 2 -> 0 <= due s dx_0 <= 5).\nProof. Qed.\n",
    );
    toy.put(
        "files/lemmas/Step_reads_Tick.v",
        "Lemma Step_reads_Tick : forall (s t : Node), NodeOK s -> NodeOK t -> EventOK Tick -> (forall x, 0 <= x <= 1 -> due s x = due t x) -> out (Step s Tick) = out (Step t Tick) /\\ (forall x, 0 <= x <= 1 -> due (node (Step s Tick)) x = due (node (Step t Tick)) x).\nProof. Qed.\n",
    );
    toy.put(
        "files/lemmas/Cover_Tick.v",
        "Lemma Cover_Tick : forall s, NodeOK s -> EventOK Tick -> exists c, In c (map fst Cases_Tick.cases_Tick) /\\ snd c = Tick /\\ (forall x, 0 <= x <= 2 -> due (fst c) x = due s x).\nProof. Qed.\n",
    );
    toy.put(
        "examples/demo/out/lease_core/src/lib.rs",
        "#![no_std]\n#![forbid(unsafe_code)]\nmod step;\npub struct Node { pub(crate) due: [i8; 3] }\npub enum Event { Tick }\npub struct NodeOut { pub(crate) node: Node, pub(crate) out: Option<i8> }\n",
    );
    toy.put(
        "examples/demo/out/lease_core/src/step.rs",
        "use crate::{Event, Node, NodeOut};\npub fn step(s: Node, e: Event) -> NodeOut { match e { Event::Tick => { let _ = s.due; NodeOut { node: s, out: None } } } }\n",
    );
    let err = toy.verify_result().unwrap_err().to_string();
    assert!(err.contains("differ from Domain_read_Node"), "{err}");
}

#[test]
fn handles_suffix_fields_negative_bounds_multiline_module_and_single_branch_of_message() {
    let mut toy = ToyCoreGate::new();
    toy.set_arms(&["EvOnly"]);
    toy.put(
        "fake/print_spec.out",
        "\
Record Node : Set := mkNode { data : Corelib.Numbers.BinNums.Z -> Corelib.Numbers.BinNums.Z;  a : Corelib.Numbers.BinNums.Z -> Corelib.Numbers.BinNums.Z }.
Inductive Event : Set :=  EvOnly : Proof.Spec.Event.
Record NodeOut : Set := mkOut { node : Proof.Spec.Node;  out : Corelib.Init.Datatypes.list Proof.Spec.Message }.
Proof.Spec.InitNode
     : Proof.Spec.Node
Module Proof.Spec := Struct
  Record Constants : Set := mkConstants { N : Corelib.Numbers.BinNums.Z }.
  Definition LocalEventOK : Proof.Spec.Constants -> Proof.Spec.Event -> Prop.
  Definition MessageOK : Proof.Spec.Constants -> Proof.Spec.Message -> Prop.
  Definition of_message : Proof.Spec.Message -> Proof.Spec.Event.
  Definition Assumptions : Proof.Spec.Constants -> Prop.
End
",
    );
    toy.put(
        "fake/print_of_message.out",
        "of_message = fun m => match m with Proof.Spec.Only => (Proof.Spec.EvOnly) end\n",
    );
    toy.put(
        "files/lemmas/Domain_read.v",
        "Lemma Domain_read_Node : forall s, NodeOK s <-> (forall dx_0, (-1) <= dx_0 <= 2 -> 0 <= data s dx_0 <= 5) /\\ (forall dx_0, 0 <= dx_0 <= 1 -> 0 <= a s dx_0 <= 1).\nProof. Qed.\n",
    );
    toy.put(
        "files/lemmas/Step_reads_EvOnly.v",
        "Lemma Step_reads_EvOnly : forall (s t : Node), NodeOK s -> NodeOK t -> MessageOK Only -> (forall x, (-1) <= x <= 2 -> data s x = data t x) -> out (Step s (of_message Only)) = out (Step t (of_message Only)) /\\ (forall x, (-1) <= x <= 2 -> data (node (Step s (of_message Only))) x = data (node (Step t (of_message Only))) x) /\\ (forall x, 0 <= x <= 1 -> kept_or_same (a s x) (a (node (Step s (of_message Only))) x) (a t x) (a (node (Step t (of_message Only))) x)).\nProof. Qed.\n",
    );
    toy.put(
        "files/lemmas/Cover_EvOnly.v",
        "Lemma Cover_EvOnly : forall s, NodeOK s -> MessageOK Only -> exists c c', In c (map fst Cases_EvOnly.cases_EvOnly) /\\ In c' (map fst Cases_EvOnly.cases_EvOnly) /\\ snd c = EvOnly /\\ (forall x, (-1) <= x <= 2 -> data (fst c) x = data s x) /\\ snd c' = EvOnly /\\ (forall x, (-1) <= x <= 2 -> data (fst c') x = data s x) /\\ (forall x, 0 <= x <= 1 -> a (fst c) x <> a (fst c') x).\nProof. Qed.\n",
    );
    toy.put(
        "examples/demo/out/lease_core/src/lib.rs",
        "#![no_std]\n#![forbid(unsafe_code)]\nmod step;\npub struct Node { pub(crate) data: [i8; 4], pub(crate) a: [i8; 2] }\npub enum Event { EvOnly }\npub struct NodeOut { pub(crate) node: Node, pub(crate) out: Option<i8> }\n",
    );
    toy.put(
        "examples/demo/out/lease_core/src/step.rs",
        "use crate::{Event, Node, NodeOut};\npub fn step(s: Node, e: Event) -> NodeOut { match e { Event::EvOnly => { let _ = s.data; NodeOut { node: s, out: None } } } }\n",
    );
    let (proved, log) = toy.verify();
    assert!(proved.is_proved(), "{log}");
    let reads = toy.probe("Step_reads_EvOnly");
    assert!(reads.contains("(-1) <= x <= 2"), "{reads}");
    assert!(reads.contains("kept_or_same"), "{reads}");
    assert!(
        reads.contains("Proof.Spec.MessageOK Proof.Spec.Only"),
        "{reads}"
    );
    let cover = toy.probe("Cover_EvOnly");
    assert!(
        cover.contains("Proof.Spec.a (fst c) x <> Proof.Spec.a (fst c') x"),
        "{cover}"
    );
}
