// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Pure-Rust unit tests for library-only `ultrastate_reads`, `#![forbid(unsafe_code)]`, and 1:1
//! Rocq <-> Rust identifier mapping.

use crate::utils_tests::toy_core_gate::{ToyCoreGate, CLEAN_LIB_RS};

#[test]
fn excludes_src_bin_and_enforces_forbid_unsafe_code() {
    {
        // `CLEAN_CHECK_RS` uses `std::fs` and `println!` and passes because `src/bin/` is excluded.
        let toy = ToyCoreGate::new();
        let (proved, log) = toy.verify();
        assert!(proved.is_proved(), "{log}");
    }
    {
        let toy = ToyCoreGate::new();
        let no_forbid = CLEAN_LIB_RS.replace("#![forbid(unsafe_code)]\n", "");
        toy.put("examples/demo/out/lease_core/src/lib.rs", &no_forbid);
        let (proved, log) = toy.verify();
        assert!(!proved.is_proved());
        assert!(log.contains("#![forbid(unsafe_code)]"), "{log}");
    }
    {
        let toy = ToyCoreGate::new();
        let outer_only = CLEAN_LIB_RS.replace("#![forbid(unsafe_code)]", "#[forbid(unsafe_code)]");
        toy.put("examples/demo/out/lease_core/src/lib.rs", &outer_only);
        let (proved, log) = toy.verify();
        assert!(!proved.is_proved());
        assert!(log.contains("#![forbid(unsafe_code)]"), "{log}");
    }
}

#[test]
fn maps_camel_case_and_acronyms() {
    let mut toy = ToyCoreGate::new();
    toy.set_arms(&["evFull", "HTTPReq"]);
    toy.put(
        "fake/print_spec.out",
        "\
Record Node : Set := mkNode { prevBal : Corelib.Numbers.BinNums.Z }.
Inductive Event : Set :=  evFull : Proof.Spec.Event | HTTPReq : Proof.Spec.Event.
Record NodeOut : Set := mkOut { node : Proof.Spec.Node;  out : Corelib.Init.Datatypes.list Proof.Spec.Msg }.
Proof.Spec.InitNode
     : Proof.Spec.Node
Module Proof.Spec := Struct Record Constants : Set := mkConstants { N : Corelib.Numbers.BinNums.Z }. Definition EventOK : Proof.Spec.Constants -> Proof.Spec.Event -> Prop. Definition Assumptions : Proof.Spec.Constants -> Prop. End
",
    );
    toy.put(
        "files/lemmas/Domain_read.v",
        "Lemma Domain_read_Node : forall s, NodeOK s <-> 0 <= prevBal s <= 1.\nProof. Qed.\n",
    );
    toy.put(
        "files/lemmas/Step_reads_evFull.v",
        "Lemma Step_reads_evFull : forall (s t : Node), NodeOK s -> NodeOK t -> EventOK evFull -> prevBal s = prevBal t -> out (Step s evFull) = out (Step t evFull) /\\ prevBal (node (Step s evFull)) = prevBal (node (Step t evFull)).\nProof. Qed.\n",
    );
    toy.put(
        "files/lemmas/Step_reads_HTTPReq.v",
        "Lemma Step_reads_HTTPReq : forall (s t : Node), NodeOK s -> NodeOK t -> EventOK HTTPReq -> prevBal s = prevBal t -> out (Step s HTTPReq) = out (Step t HTTPReq) /\\ prevBal (node (Step s HTTPReq)) = prevBal (node (Step t HTTPReq)).\nProof. Qed.\n",
    );
    toy.put(
        "files/lemmas/Cover_evFull.v",
        "Lemma Cover_evFull : forall s, NodeOK s -> EventOK evFull -> exists c, In c (map fst Cases_evFull.cases_evFull) /\\ snd c = evFull /\\ prevBal (fst c) = prevBal s.\nProof. Qed.\n",
    );
    toy.put(
        "files/lemmas/Cover_HTTPReq.v",
        "Lemma Cover_HTTPReq : forall s, NodeOK s -> EventOK HTTPReq -> exists c, In c (map fst Cases_HTTPReq.cases_HTTPReq) /\\ snd c = HTTPReq /\\ prevBal (fst c) = prevBal s.\nProof. Qed.\n",
    );
    toy.put(
        "examples/demo/out/lease_core/src/lib.rs",
        "#![no_std]\n#![forbid(unsafe_code)]\nmod step;\npub struct Node { pub(crate) prev_bal: i8 }\npub enum Event { EvFull, HTTPReq }\npub struct NodeOut { pub(crate) node: Node, pub(crate) out: Option<i8> }\n",
    );
    toy.put(
        "examples/demo/out/lease_core/src/step.rs",
        "use crate::{Event, Node, NodeOut};\npub fn step(s: Node, e: Event) -> NodeOut { match e { Event::EvFull => { let _ = s.prev_bal; NodeOut { node: s, out: None } } Event::HTTPReq => { let _ = s.prev_bal; NodeOut { node: s, out: None } } } }\n",
    );
    let (proved, log) = toy.verify();
    assert!(proved.is_proved(), "{log}");
}

#[test]
fn refuses_identifier_collision() {
    let mut toy = ToyCoreGate::new();
    toy.set_arms(&["Tick"]);
    toy.put(
        "fake/print_spec.out",
        "\
Record Node : Set := mkNode { fooBar : Corelib.Numbers.BinNums.Z;  foo_bar : Corelib.Numbers.BinNums.Z }.
Inductive Event : Set :=  Tick : Proof.Spec.Event.
Record NodeOut : Set := mkOut { node : Proof.Spec.Node;  out : Corelib.Init.Datatypes.list Proof.Spec.Msg }.
Proof.Spec.InitNode
     : Proof.Spec.Node
Module Proof.Spec := Struct Record Constants : Set := mkConstants { N : Corelib.Numbers.BinNums.Z }. Definition EventOK : Proof.Spec.Constants -> Proof.Spec.Event -> Prop. Definition Assumptions : Proof.Spec.Constants -> Prop. End
",
    );
    toy.put(
        "files/lemmas/Domain_read.v",
        "Lemma Domain_read_Node : forall s, NodeOK s <-> 0 <= fooBar s <= 1 /\\ 0 <= foo_bar s <= 1.\nProof. Qed.\n",
    );
    toy.put(
        "files/lemmas/Step_reads_Tick.v",
        "Lemma Step_reads_Tick : forall (s t : Node), NodeOK s -> NodeOK t -> EventOK Tick -> fooBar s = fooBar t -> foo_bar s = foo_bar t -> out (Step s Tick) = out (Step t Tick) /\\ fooBar (node (Step s Tick)) = fooBar (node (Step t Tick)) /\\ foo_bar (node (Step s Tick)) = foo_bar (node (Step t Tick)).\nProof. Qed.\n",
    );
    toy.put(
        "files/lemmas/Cover_Tick.v",
        "Lemma Cover_Tick : forall s, NodeOK s -> EventOK Tick -> exists c, In c (map fst Cases_Tick.cases_Tick) /\\ snd c = Tick /\\ fooBar (fst c) = fooBar s /\\ foo_bar (fst c) = foo_bar s.\nProof. Qed.\n",
    );
    toy.put(
        "examples/demo/out/lease_core/src/lib.rs",
        "#![no_std]\n#![forbid(unsafe_code)]\nmod step;\npub struct Node { pub(crate) foo_bar: i8 }\npub enum Event { Tick }\npub struct NodeOut { pub(crate) node: Node, pub(crate) out: Option<i8> }\n",
    );
    toy.put(
        "examples/demo/out/lease_core/src/step.rs",
        "use crate::{Event, Node, NodeOut};\npub fn step(s: Node, e: Event) -> NodeOut { match e { Event::Tick => NodeOut { node: s, out: None } } }\n",
    );
    let (proved, log) = toy.verify();
    assert!(!proved.is_proved());
    assert!(log.contains("collide as Rust name `foo_bar`"), "{log}");
}

#[test]
fn refuses_extra_field_read_whole_node_read_and_missing_arm() {
    {
        let toy = ToyCoreGate::new();
        toy.put(
            "examples/demo/out/lease_core/src/step.rs",
            "use crate::{Event, Node, NodeOut};\n\
             pub fn step(s: Node, e: Event) -> NodeOut {\n\
               match e {\n\
                 Event::Tick { time } => { let _ = (s.now, s.holder, time); NodeOut { node: s, out: None } }\n\
                 Event::Acquire { client } => { let _ = (s.now, s.holder, s.deadline, client); NodeOut { node: s, out: None } }\n\
                 Event::Release { client } => { let _ = (s.holder, client); NodeOut { node: s, out: None } }\n\
               }\n\
             }\n",
        );
        let (proved, log) = toy.verify();
        assert!(!proved.is_proved());
        assert!(log.contains("outside Step_reads_Tick"), "{log}");
    }
    {
        let toy = ToyCoreGate::new();
        toy.put(
            "examples/demo/out/lease_core/src/step.rs",
            "use crate::{Event, Node, NodeOut};\n\
             fn leak(n: Node) -> i8 { leak(n) }\n\
             pub fn step(s: Node, e: Event) -> NodeOut {\n\
               match e {\n\
                 Event::Tick { time } => { let _ = (leak(s), time); NodeOut { node: s, out: None } }\n\
                 Event::Acquire { client } => { let _ = (s.now, s.holder, s.deadline, client); NodeOut { node: s, out: None } }\n\
                 Event::Release { client } => { let _ = (s.holder, client); NodeOut { node: s, out: None } }\n\
               }\n\
             }\n",
        );
        let (proved, log) = toy.verify();
        assert!(!proved.is_proved());
        assert!(
            log.contains("reads `holder`") || log.contains("whole node"),
            "{log}"
        );
    }
    {
        let toy = ToyCoreGate::new();
        toy.put(
            "examples/demo/out/lease_core/src/step.rs",
            "use crate::{Event, Node, NodeOut};\n\
             pub fn step(s: Node, e: Event) -> NodeOut {\n\
               match e {\n\
                 Event::Tick { time } => { let _ = (s.now, time); NodeOut { node: s, out: None } }\n\
                 Event::Acquire { client } => { let _ = (s.now, s.holder, s.deadline, client); NodeOut { node: s, out: None } }\n\
               }\n\
             }\n",
        );
        let (proved, log) = toy.verify();
        assert!(!proved.is_proved());
        assert!(log.contains("missing arm `Release`"), "{log}");
    }
}
