// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Emits `Step_closed.v` using `UltraStep.Step.closed_script`.

use super::helpers::{format_instance_expr, HEADER};
use crate::{CoreDomains, CoreShape, RustGenError};

pub(super) fn emit_step_closed_v(
    shape: &CoreShape,
    domains: &CoreDomains,
) -> Result<String, RustGenError> {
    let instance = format_instance_expr(shape, domains)?;
    let out_elem = shape.out_elem_type();
    let (hyp, proof_head) = if shape.is_cluster() {
        (
            "(LocalEventOK e \\/ exists m, MessageOK m /\\ e = of_message m)",
            "destruct He as [He | [m [Hm ->]]]; [destruct e | destruct m]",
        )
    } else {
        ("EventOK e", "destruct e")
    };
    let mut out = String::from(HEADER);
    out.push_str(&format!(
        "From Stdlib Require Import ZArith Lia List Bool.\n\
         From UltraState Require Import Ranges Majority Update Finite Sequences Tables Tactic.\n\
         From UltraStep Require Import Step.\n\
         From Proof Require Import Spec Names.\n\
         Open Scope Z_scope.\n\n\
         Local Instance _inst : Constants := {instance}.\n\n\
         Lemma Step_closed : forall (s : Node) (e : Event),\n\
           NodeOK s ->\n\
           {hyp} ->\n\
           NodeOK (node (Step s e)) /\\ Forall {out_elem}OK (out (Step s e)).\n\
         Proof.\n\
           intros s e Hs He.\n\
           {proof_head}; unfold_spec; unfold_domains; cbn in *; closed_script.\n\
         Qed.\n"
    ));
    Ok(out)
}
