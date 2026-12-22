// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
use crate::utils_tests::{Case, definition};

fn cell(name: &str) -> Case {
    Case::cell(name)
        .adding("Zero == nodes[0].term = 0")
        .property("Zero")
}

#[test]
fn test_a_value_beside_a_record_set_told_apart_by_a_flag() {
    let spec = cell("domains_told").spec();
    let expected = r"Definition SlotOK (a : Slot) : Prop := (some a = true -> 0 <= val a <= Max) /\ (some a = false -> a = None).";
    assert_eq!(definition(&spec, "SlotOK"), expected);
}

#[test]
fn test_a_value_beside_a_record_set_with_the_same_flag() {
    // `None` has `some = TRUE` too: the flag tells nothing, and the domain is a disjunction.
    let spec = cell("domains_not_told")
        .with("None == [some |-> FALSE", "None == [some |-> TRUE")
        .spec();
    let expected =
        r"Definition SlotOK (a : Slot) : Prop := a = None \/ some a = true /\ 0 <= val a <= Max.";
    assert_eq!(definition(&spec, "SlotOK"), expected);
}

#[test]
fn test_the_domains_of_the_node_and_of_the_messages() {
    let spec = cell("domains_node").spec();
    let node = r"Definition NodeOK (a : Node) : Prop :=
  Server (me a) /\
  0 <= term a <= Max /\
  (Server (lead a) \/ lead a = Nil) /\
  (forall x, seen a x = true -> Server x) /\
  (forall x, Server x -> 0 <= count a x <= Max) /\
  (forall x, Server x -> SlotOK (slots a x)).";
    assert_eq!(definition(&spec, "NodeOK"), node);
    let message = r"Definition MessageOK (m : Message) : Prop :=
  match m with
  | Ping a1 a2 => Server a1 /\ 0 <= a2 <= Max
  | Pong a1 a2 => Server a1 /\ Server a2
  end.";
    assert_eq!(definition(&spec, "MessageOK"), message);
    let events = r"Definition LocalEventOK (e : Event) : Prop :=
  match e with
  | Tick => True
  | Stop => True
  | Pick a1 a2 => SubsetOf (members N) a1 /\ 0 <= a2 <= Max
  | _ => False
  end.";
    assert_eq!(definition(&spec, "LocalEventOK"), events);
}
