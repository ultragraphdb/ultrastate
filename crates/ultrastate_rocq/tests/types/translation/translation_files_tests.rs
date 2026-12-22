// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use crate::utils_tests::{Case, definition};

const PROPERTY: &str = "Zero == nodes[0].term = 0";

fn cell(name: &str) -> Case {
    Case::cell(name).adding(PROPERTY).property("Zero")
}

#[test]
fn test_spec_holds_the_machine_of_the_cluster() {
    let spec = cell("files_machine").spec();
    let init = r"Definition Init (st : State) : Prop :=
  (forall q, Server q -> nodes st q = InitNode q) /\
  (forall m, ~ net st m) /\
  (forall q x, Server q -> ~ grown st q x) /\
  (forall q, Server q -> last st q = 0).";
    assert_eq!(definition(&spec, "Init"), init);
    let take = r"Definition Take (p : Z) (e : Event) (st st' : State) : Prop :=
  let r := Step (nodes st p) e in
  (~ NodeEq (node r) (nodes st p) \/ ~ (forall m, In m (out r) -> net st m)) /\
  (forall q, nodes st' q = upd (nodes st) p (node r) q) /\
  (forall m, net st' m <-> net st m \/ In m (out r)) /\
  (forall q x,
      grown st' q x <->
        (if term (nodes st p) <? term (node r)
          then if q =? p then grown st q x \/ x = (term (node r), p) else grown st q x
          else grown st q x)) /\
  (forall q, last st' q = (if q =? p then term (node r) else last st q)).";
    assert_eq!(definition(&spec, "Take"), take);
    let next = r"Definition Next (st st' : State) : Prop :=
  exists p, Server p /\
    ((exists e, LocalEventOK e /\ Take p e st st') \/
     (exists m, net st m /\ to_of m = p /\ Take p (of_message m) st st')).";
    assert_eq!(definition(&spec, "Next"), next);
    let assumptions = r"Definition Assumptions : Prop := (0 <= N /\ N <> 0) /\ 0 <= Max.";
    assert_eq!(definition(&spec, "Assumptions"), assumptions);
}

#[test]
fn test_spec_holds_the_step_of_a_node() {
    let spec = cell("files_step").spec();
    let step = r"Definition Step (s : Node) (e : Event) : NodeOut :=
  match e with
  | Tick =>
    if term s <? Max
    then Quiet (mkNode (me s) (term s + 1) (lead s) (flag s) (role s) (seen s) (count s) (slots s))
    else Quiet s
  | Stop => Quiet (InitNode (me s))
  | Pick e_q e_d =>
    Quiet (mkNode (me s) (term s) (lead s) (flag s) (role s) e_q (upd (count s) (me s) e_d) (slots s))
  | EvPing e_to _ => Send s (Pong (me s) e_to)
  | EvPong _ e_from =>
    Quiet
      (mkNode (me s) (term s) (lead s) (flag s) (role s) (fun x => seen s x || (x =? e_from)) (count s) (slots s))
  end.";
    assert_eq!(definition(&spec, "Step"), step);
    let node = r"Definition InitNode (p : Z) : Node := mkNode p 0 Nil false Idle (fun _ => false) (fun _ => 0) (fun _ => None).";
    assert_eq!(definition(&spec, "InitNode"), node);
}

#[test]
fn test_spec_holds_the_types() {
    let spec = cell("files_types").spec();
    let parts = [
        "Class Constants := mkConstants { N : Z; Max : Z; Buggy : bool }.\nAbbreviation Server := (Member N).\n",
        "Inductive Role := Idle | Busy.\n",
        "Record Slot := mkSlot { some : bool; val : Z }.\n",
        "Record Node := mkNode {\n  me : Z; term : Z; lead : Z; flag : bool; role : Role; seen : Z -> bool; count : Z -> Z; slots : Z -> Slot }.\n",
        "Inductive Message :=\n| Ping (to : Z) (term : Z)\n| Pong (to : Z) (from : Z).\n",
        "Inductive Event :=\n| Tick\n| Stop\n| Pick (q : Z -> bool) (d : Z)\n| EvPing (to : Z) (term : Z)\n| EvPong (to : Z) (from : Z).\n",
        "Record State := mkState {\n  nodes : Z -> Node; net : Message -> Prop; grown : Z -> Z * Z -> Prop; last : Z -> Z }.\n",
    ];
    for part in parts {
        assert!(spec.contains(part), "{part}");
    }
}

#[test]
fn test_exec_holds_the_successors() {
    let exec = cell("files_exec").exec();
    let take = r"Definition takeX (p : Z) (e : Event) (sx : StateX) : list StateX :=
  let r := Step (nodesX sx p) e in
  if negb (Node_eqb (node r) (nodesX sx p)) ||
     negb (forallb (fun m => existsb (Message_eqb m) (netX sx)) (out r))
  then [mkStateX (upd (nodesX sx) p (node r)) (netX sx ++ out r)
          (fun q =>
              if term (nodesX sx p) <? term (node r)
              then if q =? p then grownX sx q ++ [(term (node r), p)] else grownX sx q
              else grownX sx q) (fun q => if q =? p then term (node r) else lastX sx q)]
  else [].";
    assert_eq!(definition(&exec, "takeX"), take);
    let events = r"Definition local_events : list Event :=
  [Tick] ++
  [Stop] ++
  flat_map (fun a1 => flat_map (fun a2 => [Pick (mem a1) a2]) (zr 0 Max)) (subsets (members N)).";
    assert_eq!(definition(&exec, "local_events"), events);
    let init = r"Definition initX : StateX := mkStateX (fun q => InitNode q) [] (fun q => []) (fun q => 0).";
    assert_eq!(definition(&exec, "initX"), init);
    let decided = r"Theorem Zero_ok : forall sx, decides (Zero (den sx)) (ZeroX sx).
Proof. intros. unfold Zero, ZeroX. cbn [nodes net grown last den]. decide_by ltac:(first [ equal ]). Qed.";
    assert!(exec.contains(decided));
}

#[test]
fn test_a_variable_named_like_a_placeholder_is_named_once() {
    // The text of the machine names the variables of the nodes and the network in a template:
    // a name that holds the word of another is not replaced again.
    let case = cell("files_placeholder")
        .with("VARIABLES nodes, net,", "VARIABLES NETnodes, net,")
        .with("vars == <<nodes,", "vars == <<NETnodes,")
        .with(
            "/\\ nodes \\in [Server -> Node]",
            "/\\ NETnodes \\in [Server -> Node]",
        )
        .with(
            "/\\ nodes = [p \\in Server |-> InitNode(p)]",
            "/\\ NETnodes = [p \\in Server |-> InitNode(p)]",
        )
        .with(
            "LET r == Step(nodes[p], e)",
            "LET r == Step(NETnodes[p], e)",
        )
        .with("IN  /\\ r.node # nodes[p]", "IN  /\\ r.node # NETnodes[p]")
        .with(
            "/\\ nodes' = [nodes EXCEPT",
            "/\\ NETnodes' = [NETnodes EXCEPT",
        )
        .with(
            "IF r.node.term > nodes[p].term",
            "IF r.node.term > NETnodes[p].term",
        )
        .with(
            "Holds == TypeOK /\\ \\A p \\in Server : nodes[p].term",
            "Holds == TypeOK /\\ \\A p \\in Server : NETnodes[p].term",
        )
        .with(PROPERTY, "Zero == NETnodes[0].term = 0");
    let (spec, exec) = case.texts();
    assert!(spec.contains("  let r := Step (NETnodes st p) e in\n"));
    assert!(spec.contains("  (forall q, NETnodes st' q = upd (NETnodes st) p (node r) q) /\\\n"));
    assert!(exec.contains("Lemma guard_ok : forall p e sx, let r := Step (NETnodesX sx p) e in\n"));
}
