// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Fake `rocq`, `rustc`, `cargo`, and `explorer` fixtures for pure-Rust `ClusterGate` and
//! `ClusterReceipt` unit tests.

/// Rocq 9.x `Print Proof.Spec.{Node, Event, NodeOut, Assumptions, InitNode}` for `counter`.
pub const COUNTER_PRINT_SPEC: &str = "\
Record Node : Set := mkNode { me : Corelib.Numbers.BinNums.Z;  count : Corelib.Numbers.BinNums.Z;  heard : Corelib.Numbers.BinNums.Z }.
Inductive Event : Set :=  Tick : Proof.Spec.Event | Tell : Corelib.Numbers.BinNums.Z -> Proof.Spec.Event | EvFull : Corelib.Numbers.BinNums.Z -> Corelib.Numbers.BinNums.Z -> Proof.Spec.Event.
Record NodeOut : Set := mkOut { node : Proof.Spec.Node;  out : Corelib.Init.Datatypes.list Proof.Spec.Message }.
Assumptions = fun C : Proof.Spec.Constants => (0 <= Proof.Spec.N C /\\ Proof.Spec.N C <> 0) /\\ 0 <= Proof.Spec.Max C.
Proof.Spec.InitNode
     : Corelib.Numbers.BinNums.Z -> Proof.Spec.Node
Module Proof.Spec := Struct Definition NodeOK : Proof.Spec.Constants -> Proof.Spec.Node -> Prop. Definition LocalEventOK : Proof.Spec.Constants -> Proof.Spec.Event -> Prop. Definition MessageOK : Proof.Spec.Constants -> Proof.Spec.Message -> Prop. Definition of_message : Proof.Spec.Message -> Proof.Spec.Event. Definition NodeEq : Proof.Spec.Node -> Proof.Spec.Node -> Prop. Definition InitNode : Corelib.Numbers.BinNums.Z -> Proof.Spec.Node. Definition Step : Proof.Spec.Constants -> Proof.Spec.Node -> Proof.Spec.Event -> Proof.Spec.NodeOut. Definition Assumptions : Proof.Spec.Constants -> Prop. End
";

/// Rocq 9.x `Print Proof.Spec.of_message.` output for `counter`.
pub const COUNTER_OF_MESSAGE: &str =
    "of_message = fun m => match m with | Full a1 a2 => EvFull a1 a2 end\n";

/// Real Rocq 9.x `cluster_print_probe` output for `counter` (0-index set history `full`).
pub const COUNTER_PRINT_CLUSTER: &str = "\
Record State : Type := mkState { nodes : Corelib.Numbers.BinNums.Z -> Proof.Spec.Node;  net : Proof.Spec.Message -> Prop;  full : Corelib.Numbers.BinNums.Z -> Prop }.
Proof.Spec.Init = fun (C : Proof.Spec.Constants) (st : Proof.Spec.State) => (forall q : Corelib.Numbers.BinNums.Z, Proof.Spec.Server q -> Proof.Spec.nodes st q = Proof.Spec.InitNode q) /\\ (forall m : Proof.Spec.Message, ~ Proof.Spec.net st m) /\\ (forall x : Corelib.Numbers.BinNums.Z, ~ Proof.Spec.full st x)
     : Proof.Spec.Constants -> Proof.Spec.State -> Prop
Record StateX : Set := mkStateX { nodesX : Corelib.Numbers.BinNums.Z -> Proof.Spec.Node;  netX : Corelib.Init.Datatypes.list Proof.Spec.Message;  fullX : Corelib.Init.Datatypes.list Corelib.Numbers.BinNums.Z }.
Proof.Exec.StateXOK = fun (C : Proof.Spec.Constants) (sx : Proof.Exec.StateX) => True
Module Proof.Exec := Struct Definition Message_eqb : Proof.Spec.Message -> Proof.Spec.Message -> Corelib.Init.Datatypes.bool. Parameter Message_eqb_ok : forall a b, True. Record StateX : Set := mkStateX { nodesX : Corelib.Numbers.BinNums.Z -> Proof.Spec.Node;  netX : Corelib.Init.Datatypes.list Proof.Spec.Message;  fullX : Corelib.Init.Datatypes.list Corelib.Numbers.BinNums.Z }. Definition StateXOK : Proof.Spec.Constants -> Proof.Exec.StateX -> Prop. Definition FullIsFullX : Proof.Spec.Constants -> Proof.Exec.StateX -> Corelib.Init.Datatypes.bool. Parameter FullIsFull_explored : Prop. Definition HeardOfFullX : Proof.Spec.Constants -> Proof.Exec.StateX -> Corelib.Init.Datatypes.bool. Parameter HeardOfFull_explored : Prop. Definition stillX : Proof.Spec.Constants -> Proof.Exec.StateX -> Corelib.Init.Datatypes.bool. End
";

/// Real Rocq 9.x `cluster_print_probe` output for `paxos_multi` (2-index set history `votes`).
pub const PAXOS_MULTI_PRINT_CLUSTER: &str = "\
Record State : Type := mkState { nodes : Corelib.Numbers.BinNums.Z -> Proof.Spec.Node;  net : Proof.Spec.Message -> Prop;  votes : Corelib.Numbers.BinNums.Z -> Corelib.Numbers.BinNums.Z -> Corelib.Numbers.BinNums.Z * Corelib.Numbers.BinNums.Z -> Prop }.
Proof.Spec.Init = fun (C : Proof.Spec.Constants) (st : Proof.Spec.State) => (forall q : Corelib.Numbers.BinNums.Z, UltraState.Majority.Member Proof.Spec.N q -> Proof.Spec.nodes st q = Proof.Spec.InitNode q) /\\ (forall m : Proof.Spec.Message, ~ Proof.Spec.net st m) /\\ (forall (q q0 : Corelib.Numbers.BinNums.Z) (x : Corelib.Numbers.BinNums.Z * Corelib.Numbers.BinNums.Z), UltraState.Majority.Member Proof.Spec.N q -> Stdlib.ZArith.BinInt.Z.le Corelib.Numbers.BinNums.Z0 q0 /\\ Stdlib.ZArith.BinInt.Z.le q0 Proof.Spec.MaxNumber -> ~ Proof.Spec.votes st q q0 x)
     : Proof.Spec.Constants -> Proof.Spec.State -> Prop
Record StateX : Set := mkStateX { nodesX : Corelib.Numbers.BinNums.Z -> Proof.Spec.Node;  netX : Corelib.Init.Datatypes.list Proof.Spec.Message;  votesX : Corelib.Numbers.BinNums.Z -> Corelib.Numbers.BinNums.Z -> Corelib.Init.Datatypes.list (Corelib.Numbers.BinNums.Z * Corelib.Numbers.BinNums.Z) }.
Proof.Exec.StateXOK = fun (C : Proof.Spec.Constants) (sx : Proof.Exec.StateX) => True
Module Proof.Exec := Struct Definition Message_eqb : Proof.Spec.Message -> Proof.Spec.Message -> Corelib.Init.Datatypes.bool. Record StateX : Set := mkStateX { nodesX : Corelib.Numbers.BinNums.Z -> Proof.Spec.Node;  netX : Corelib.Init.Datatypes.list Proof.Spec.Message;  votesX : Corelib.Numbers.BinNums.Z -> Corelib.Numbers.BinNums.Z -> Corelib.Init.Datatypes.list (Corelib.Numbers.BinNums.Z * Corelib.Numbers.BinNums.Z) }. Definition StateXOK : Proof.Spec.Constants -> Proof.Exec.StateX -> Prop. Definition FullIsFullX : Proof.Spec.Constants -> Proof.Exec.StateX -> Corelib.Init.Datatypes.bool. Parameter FullIsFull_explored : Prop. End
";

/// Real Rocq 9.x `cluster_print_probe` output for `vsr` (0-index sequence history `committed`).
pub const VSR_PRINT_CLUSTER: &str = "\
Record State : Type := mkState { nodes : Corelib.Numbers.BinNums.Z -> Proof.Spec.Node;  net : Proof.Spec.Message -> Prop;  committed : Corelib.Init.Datatypes.list Proof.Spec.Commitment }.
Proof.Spec.Init = fun (C : Proof.Spec.Constants) (st : Proof.Spec.State) => (forall q : Corelib.Numbers.BinNums.Z, Proof.Spec.Replica q -> Proof.Spec.nodes st q = Proof.Spec.InitNode q) /\\ (forall m : Proof.Spec.Message, ~ Proof.Spec.net st m) /\\ Proof.Spec.committed st = Corelib.Init.Datatypes.nil
     : Proof.Spec.Constants -> Proof.Spec.State -> Prop
Record StateX : Set := mkStateX { nodesX : Corelib.Numbers.BinNums.Z -> Proof.Spec.Node;  netX : Corelib.Init.Datatypes.list Proof.Spec.Message;  committedX : Corelib.Init.Datatypes.list Proof.Spec.Commitment }.
Proof.Exec.StateXOK = fun (C : Proof.Spec.Constants) (sx : Proof.Exec.StateX) => True
Module Proof.Exec := Struct Definition Message_eqb : Proof.Spec.Message -> Proof.Spec.Message -> Corelib.Init.Datatypes.bool. Record StateX : Set := mkStateX { nodesX : Corelib.Numbers.BinNums.Z -> Proof.Spec.Node;  netX : Corelib.Init.Datatypes.list Proof.Spec.Message;  committedX : Corelib.Init.Datatypes.list Proof.Spec.Commitment }. Definition StateXOK : Proof.Spec.Constants -> Proof.Exec.StateX -> Prop. Definition FullIsFullX : Proof.Spec.Constants -> Proof.Exec.StateX -> Corelib.Init.Datatypes.bool. Parameter FullIsFull_explored : Prop. Definition stillX : Proof.Spec.Constants -> Proof.Exec.StateX -> Corelib.Init.Datatypes.bool. End
";

/// Cluster print output with zero history fields (for refusal testing).
pub const NO_HISTORY_PRINT_CLUSTER: &str = "\
Record State : Type := mkState { nodes : Corelib.Numbers.BinNums.Z -> Proof.Spec.Node;  net : Proof.Spec.Message -> Prop }.
Proof.Spec.Init = fun (C : Proof.Spec.Constants) (st : Proof.Spec.State) => (forall q : Corelib.Numbers.BinNums.Z, Proof.Spec.Server q -> Proof.Spec.nodes st q = Proof.Spec.InitNode q) /\\ (forall m : Proof.Spec.Message, ~ Proof.Spec.net st m)
     : Proof.Spec.Constants -> Proof.Spec.State -> Prop
Record StateX : Set := mkStateX { nodesX : Corelib.Numbers.BinNums.Z -> Proof.Spec.Node;  netX : Corelib.Init.Datatypes.list Proof.Spec.Message }.
Proof.Exec.StateXOK = fun (C : Proof.Spec.Constants) (sx : Proof.Exec.StateX) => True
Module Proof.Exec := Struct Definition Message_eqb : Proof.Spec.Message -> Proof.Spec.Message -> Corelib.Init.Datatypes.bool. Record StateX : Set := mkStateX { nodesX : Corelib.Numbers.BinNums.Z -> Proof.Spec.Node;  netX : Corelib.Init.Datatypes.list Proof.Spec.Message }. Definition StateXOK : Proof.Spec.Constants -> Proof.Exec.StateX -> Prop. End
";

/// Cluster print output with nested `forall` and parenthesized tuple binder type.
pub const NESTED_HISTORY_PRINT_CLUSTER: &str = "\
Record State : Type := mkState { nodes : Corelib.Numbers.BinNums.Z -> Proof.Spec.Node;  net : Proof.Spec.Message -> Prop;  votes : Corelib.Numbers.BinNums.Z -> Corelib.Numbers.BinNums.Z -> (Corelib.Numbers.BinNums.Z * Corelib.Numbers.BinNums.Z) * Corelib.Numbers.BinNums.Z -> Prop }.
Proof.Spec.Init = fun (C : Proof.Spec.Constants) => fun (st : Proof.Spec.State) => (forall q : Corelib.Numbers.BinNums.Z, UltraState.Majority.Member Proof.Spec.N q -> Proof.Spec.nodes st q = Proof.Spec.InitNode q) /\\ (forall m : Proof.Spec.Message, ~ Proof.Spec.net st m) /\\ (forall q : Corelib.Numbers.BinNums.Z, UltraState.Majority.Member Proof.Spec.N q -> forall q0 : Corelib.Numbers.BinNums.Z, Stdlib.ZArith.BinInt.Z.le Corelib.Numbers.BinNums.Z0 q0 -> forall (x : (Corelib.Numbers.BinNums.Z * Corelib.Numbers.BinNums.Z) * Corelib.Numbers.BinNums.Z), ~ Proof.Spec.votes st q q0 x)
     : Proof.Spec.Constants -> Proof.Spec.State -> Prop
Record StateX : Set := mkStateX { nodesX : Corelib.Numbers.BinNums.Z -> Proof.Spec.Node;  netX : Corelib.Init.Datatypes.list Proof.Spec.Message;  votesX : Corelib.Numbers.BinNums.Z -> Corelib.Numbers.BinNums.Z -> Corelib.Init.Datatypes.list ((Corelib.Numbers.BinNums.Z * Corelib.Numbers.BinNums.Z) * Corelib.Numbers.BinNums.Z) }.
Proof.Exec.StateXOK = fun (C : Proof.Spec.Constants) (sx : Proof.Exec.StateX) => True
Module Proof.Exec := Struct Definition Message_eqb : Proof.Spec.Message -> Proof.Spec.Message -> Corelib.Init.Datatypes.bool. Record StateX : Set := mkStateX { nodesX : Corelib.Numbers.BinNums.Z -> Proof.Spec.Node;  netX : Corelib.Init.Datatypes.list Proof.Spec.Message }. Definition StateXOK : Proof.Spec.Constants -> Proof.Exec.StateX -> Prop. Definition FullIsFullX : Proof.Spec.Constants -> Proof.Exec.StateX -> Corelib.Init.Datatypes.bool. Parameter FullIsFull_explored : Prop. End
";

pub const COUNTER_DOMAIN_READ: &str = "\
Lemma Domain_read_Node : forall (s : Node),
  NodeOK s <-> (0 <= me s <= 1 /\\ 0 <= count s <= 2 /\\ (0 <= heard s <= 1 \\/ heard s = -1)).
Proof. intros. Qed.
";

pub const COUNTER_READS_TICK: &str = "\
Lemma Step_reads_Tick : forall (s t : Node),
  NodeOK s -> NodeOK t -> LocalEventOK Tick ->
  count s = count t ->
  out (Step s Tick) = out (Step t Tick) /\\
  kept_or_same (me s) (me (node (Step s Tick))) (me t) (me (node (Step t Tick))) /\\
  count (node (Step s Tick)) = count (node (Step t Tick)) /\\
  kept_or_same (heard s) (heard (node (Step s Tick))) (heard t) (heard (node (Step t Tick))).
Proof. intros. Qed.
";

pub const COUNTER_READS_TELL: &str = "\
Lemma Step_reads_Tell : forall (s t : Node) (a0 : Z),
  NodeOK s -> NodeOK t -> LocalEventOK (Tell a0) ->
  me s = me t ->
  out (Step s (Tell a0)) = out (Step t (Tell a0)) /\\
  me (node (Step s (Tell a0))) = me (node (Step t (Tell a0))) /\\
  kept_or_same (count s) (count (node (Step s (Tell a0)))) (count t) (count (node (Step t (Tell a0)))) /\\
  kept_or_same (heard s) (heard (node (Step s (Tell a0)))) (heard t) (heard (node (Step t (Tell a0)))).
Proof. intros. Qed.
";

pub const COUNTER_READS_EVFULL: &str = "\
Lemma Step_reads_EvFull : forall (s t : Node) (a0 a1 : Z),
  NodeOK s -> NodeOK t -> MessageOK (Full a0 a1) ->
  me s = me t ->
  out (Step s (of_message (Full a0 a1))) = out (Step t (of_message (Full a0 a1))) /\\
  me (node (Step s (of_message (Full a0 a1)))) = me (node (Step t (of_message (Full a0 a1)))) /\\
  kept_or_same (count s) (count (node (Step s (of_message (Full a0 a1))))) (count t) (count (node (Step t (of_message (Full a0 a1))))) /\\
  kept_or_same (heard s) (heard (node (Step s (of_message (Full a0 a1))))) (heard t) (heard (node (Step t (of_message (Full a0 a1))))).
Proof. intros. Qed.
";

pub const COUNTER_COVER_TICK: &str = "\
Lemma Cover_Tick : forall (s : Node),
  NodeOK s -> LocalEventOK Tick ->
  exists c c', In c (map fst Cases_Tick.cases_Tick) /\\ In c' (map fst Cases_Tick.cases_Tick) /\\
    snd c = Tick /\\ count (fst c) = count s /\\ snd c' = Tick /\\ count (fst c') = count s /\\
    me (fst c) <> me (fst c') /\\ heard (fst c) <> heard (fst c').
Proof. intros. Qed.
";

pub const COUNTER_COVER_TELL: &str = "\
Lemma Cover_Tell : forall (s : Node) (a0 : Z),
  NodeOK s -> LocalEventOK (Tell a0) ->
  exists c c', In c (map fst Cases_Tell.cases_Tell) /\\ In c' (map fst Cases_Tell.cases_Tell) /\\
    snd c = Tell a0 /\\ me (fst c) = me s /\\ snd c' = Tell a0 /\\ me (fst c') = me s /\\
    count (fst c) <> count (fst c') /\\ heard (fst c) <> heard (fst c').
Proof. intros. Qed.
";

pub const COUNTER_COVER_EVFULL: &str = "\
Lemma Cover_EvFull : forall (s : Node) (a0 a1 : Z),
  NodeOK s -> MessageOK (Full a0 a1) ->
  exists c c', In c (map fst Cases_EvFull.cases_EvFull) /\\ In c' (map fst Cases_EvFull.cases_EvFull) /\\
    snd c = of_message (Full a0 a1) /\\ me (fst c) = me s /\\
    snd c' = of_message (Full a0 a1) /\\ me (fst c') = me s /\\
    count (fst c) <> count (fst c') /\\ heard (fst c) <> heard (fst c').
Proof. intros. Qed.
";

pub const DEFAULT_STATES_TXT: &str = "\
search covering
states 3
files 1
per_file 5000
steps 5
conditions Next_covers
covered FullIsFull FullIsFull_covered
";

pub const DEFAULT_SWEEP_TXT: &str = "kept=3, visited=4, expanded=3, controls=3, events=5, steps=5, depth=2, sec=0\ncovered: FullIsFull\nnot covered: HeardOfFull\n";

pub const DEFAULT_STATES_1_V: &str = "\
(* fake states *)
Definition cases' : list Cases' := nil.
Lemma states_agree : compare' cases' = Agree 3 5.
Proof. computed_once. Qed.
";

pub const COUNTER_LIB_RS: &str = "\
#![no_std]
#![forbid(unsafe_code)]
mod step;
pub struct Node { pub(crate) me: i8, pub(crate) count: i8, pub(crate) heard: i8 }
pub enum Event { Tick, Tell { to: i8 }, EvFull { to: i8, from: i8 } }
pub struct NodeOut { pub(crate) node: Node, pub(crate) out: Option<i8> }
pub use step::step;
";

pub const COUNTER_STEP_RS: &str = "\
use crate::{Event, Node, NodeOut};
pub fn step(s: Node, e: Event) -> NodeOut {
    match e {
        Event::Tick => { let mut r = s; r.count = s.count + 1; NodeOut { node: r, out: None } }
        Event::Tell { to } => { let _ = (s.me, to); NodeOut { node: s, out: None } }
        Event::EvFull { to, from } => { let _ = (s.me, to, from); NodeOut { node: s, out: None } }
    }
}
";
