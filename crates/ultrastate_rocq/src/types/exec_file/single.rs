// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use crate::types::translation::Translation;

/// The successor by one event, and the successors by all.
pub(super) fn successors(translation: &Translation) -> String {
    let state = &translation.nodes;
    format!(
        "Definition takeX (e : Event) (sx : StateX) : StateX := mkStateX (node (Step ({state}X sx) e)).\n\
         Definition nextX (sx : StateX) : list StateX := map (fun e => takeX e sx) EventX.\n"
    )
}

/// The proofs that the initial state and the successors of a single machine are those of the
/// specification.
pub(super) const PROOFS: &str = r"(* The two forms agree. *)
Lemma EventX_ok : forall e, EventOK e <-> In e EventX.
Proof.
  intros e. unfold EventX. split.
  - destruct e; simpl EventOK; intros H; in_union.
  - intros H. from_union; simpl; in_domains.
Qed.

Theorem init_ok : Init (den initX) /\ forall st, Init st -> Same st (den initX).
Proof. split; [reflexivity | intros st H; exact H]. Qed.
Theorem next_sound : forall sx y, In y (nextX sx) -> Next (den sx) (den y).
Proof.
  intros sx y H. apply in_map_iff in H. destruct H as [e [<- He]]. exists e.
  split; [apply EventX_ok, He | reflexivity].
Qed.
Theorem next_complete : forall sx st, Next (den sx) st -> exists y, In y (nextX sx) /\ Same st (den y).
Proof.
  intros sx st [e [He H]]. exists (takeX e sx). split; [|exact H].
  apply in_map_iff. exists e. split; [reflexivity | apply EventX_ok, He].
Qed.
";
