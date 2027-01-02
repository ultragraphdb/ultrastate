// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Proposition clause builders shared by `probe` generators.

use crate::types::core_gate::plan::FieldBounds;
use crate::types::core_gate::printed_core::{CoreField, CoreFieldKind, PrintedCoreSpec};

pub(super) fn event_expr_and_hyp(
    spec: &PrintedCoreSpec,
    arm: &str,
    arg_names: &[String],
) -> (String, String) {
    if let Some(msg_ctor) = spec.arrival_message().get(arm) {
        let m_expr = if arg_names.is_empty() {
            format!("Proof.Spec.{msg_ctor}")
        } else {
            format!("(Proof.Spec.{msg_ctor} {})", arg_names.join(" "))
        };
        (
            format!("(Proof.Spec.of_message {m_expr})"),
            format!("Proof.Spec.MessageOK {m_expr}"),
        )
    } else {
        let e_expr = if arg_names.is_empty() {
            format!("Proof.Spec.{arm}")
        } else {
            format!("(Proof.Spec.{arm} {})", arg_names.join(" "))
        };
        let pred = if spec.is_cluster() {
            "Proof.Spec.LocalEventOK"
        } else {
            "Proof.Spec.EventOK"
        };
        (e_expr.clone(), format!("{pred} {e_expr}"))
    }
}

/// For `Cover_<Arm>`, `snd c = <Arm> a0 ...` directly matches `cover.rs`, while cluster arrival
/// hypotheses still use `MessageOK (<MsgCtor> a0 ...)`.
pub(super) fn cover_event_expr_and_hyp(
    spec: &PrintedCoreSpec,
    arm: &str,
    arg_names: &[String],
) -> (String, String) {
    let e_expr = if arg_names.is_empty() {
        format!("Proof.Spec.{arm}")
    } else {
        format!("(Proof.Spec.{arm} {})", arg_names.join(" "))
    };
    let ev_hyp = if let Some(msg_ctor) = spec.arrival_message().get(arm) {
        let m_expr = if arg_names.is_empty() {
            format!("Proof.Spec.{msg_ctor}")
        } else {
            format!("(Proof.Spec.{msg_ctor} {})", arg_names.join(" "))
        };
        format!("Proof.Spec.MessageOK {m_expr}")
    } else {
        let pred = if spec.is_cluster() {
            "Proof.Spec.LocalEventOK"
        } else {
            "Proof.Spec.EventOK"
        };
        format!("{pred} {e_expr}")
    };
    (e_expr, ev_hyp)
}

pub(super) fn agree_clause(fname: &str, bounds: &FieldBounds) -> String {
    match bounds {
        FieldBounds::Plain => format!("Proof.Spec.{fname} s = Proof.Spec.{fname} t"),
        FieldBounds::Range1 { lo, hi } => format!(
            "(forall x, {lo} <= x <= {hi} -> Proof.Spec.{fname} s x = Proof.Spec.{fname} t x)"
        ),
        FieldBounds::Range2 {
            outer_lo,
            outer_hi,
            inner_lo,
            inner_hi,
        } => format!(
            "(forall x, {outer_lo} <= x <= {outer_hi} -> forall y, {inner_lo} <= y <= {inner_hi} -> Proof.Spec.{fname} s x y = Proof.Spec.{fname} t x y)"
        ),
    }
}

pub(super) fn eq_after_clause(fname: &str, bounds: &FieldBounds, ev: &str) -> String {
    let lhs = format!("Proof.Spec.{fname} (Proof.Spec.node (Proof.Spec.Step s {ev}))");
    let rhs = format!("Proof.Spec.{fname} (Proof.Spec.node (Proof.Spec.Step t {ev}))");
    match bounds {
        FieldBounds::Plain => format!("{lhs} = {rhs}"),
        FieldBounds::Range1 { lo, hi } => {
            format!("(forall x, {lo} <= x <= {hi} -> {lhs} x = {rhs} x)")
        }
        FieldBounds::Range2 {
            outer_lo,
            outer_hi,
            inner_lo,
            inner_hi,
        } => format!(
            "(forall x, {outer_lo} <= x <= {outer_hi} -> forall y, {inner_lo} <= y <= {inner_hi} -> {lhs} x y = {rhs} x y)"
        ),
    }
}

pub(super) fn kept_after_clause(fname: &str, bounds: &FieldBounds, ev: &str) -> String {
    let a = format!("Proof.Spec.{fname} s");
    let a2 = format!("Proof.Spec.{fname} (Proof.Spec.node (Proof.Spec.Step s {ev}))");
    let b = format!("Proof.Spec.{fname} t");
    let b2 = format!("Proof.Spec.{fname} (Proof.Spec.node (Proof.Spec.Step t {ev}))");
    match bounds {
        FieldBounds::Plain => format!("UltraStep.Step.kept_or_same ({a}) ({a2}) ({b}) ({b2})"),
        FieldBounds::Range1 { lo, hi } => format!(
            "(forall x, {lo} <= x <= {hi} -> UltraStep.Step.kept_or_same ({a} x) ({a2} x) ({b} x) ({b2} x))"
        ),
        FieldBounds::Range2 {
            outer_lo,
            outer_hi,
            inner_lo,
            inner_hi,
        } => format!(
            "(forall x, {outer_lo} <= x <= {outer_hi} -> forall y, {inner_lo} <= y <= {inner_hi} -> UltraStep.Step.kept_or_same ({a} x y) ({a2} x y) ({b} x y) ({b2} x y))"
        ),
    }
}

pub(super) fn cover_eq_clause(fname: &str, bounds: &FieldBounds, case_var: &str) -> String {
    match bounds {
        FieldBounds::Plain => {
            format!("Proof.Spec.{fname} (fst {case_var}) = Proof.Spec.{fname} s")
        }
        FieldBounds::Range1 { lo, hi } => format!(
            "(forall x, {lo} <= x <= {hi} -> Proof.Spec.{fname} (fst {case_var}) x = Proof.Spec.{fname} s x)"
        ),
        FieldBounds::Range2 {
            outer_lo,
            outer_hi,
            inner_lo,
            inner_hi,
        } => format!(
            "(forall x, {outer_lo} <= x <= {outer_hi} -> forall y, {inner_lo} <= y <= {inner_hi} -> Proof.Spec.{fname} (fst {case_var}) x y = Proof.Spec.{fname} s x y)"
        ),
    }
}

pub(super) fn cover_diff_clause(fname: &str, bounds: &FieldBounds) -> String {
    match bounds {
        FieldBounds::Plain => format!("Proof.Spec.{fname} (fst c) <> Proof.Spec.{fname} (fst c')"),
        FieldBounds::Range1 { lo, hi } => format!(
            "(forall x, {lo} <= x <= {hi} -> Proof.Spec.{fname} (fst c) x <> Proof.Spec.{fname} (fst c') x)"
        ),
        FieldBounds::Range2 {
            outer_lo,
            outer_hi,
            inner_lo,
            inner_hi,
        } => format!(
            "(forall x, {outer_lo} <= x <= {outer_hi} -> forall y, {inner_lo} <= y <= {inner_hi} -> Proof.Spec.{fname} (fst c) x y <> Proof.Spec.{fname} (fst c') x y)"
        ),
    }
}

pub(super) fn singleton_lemma(name: &str, field: &CoreField, bounds: &FieldBounds) -> String {
    let f = field.name();
    let concl = match field.kind() {
        CoreFieldKind::Plain => format!("Proof.Spec.{f} s = Proof.Spec.{f} t"),
        CoreFieldKind::Fun1 => match bounds {
            FieldBounds::Range1 { lo, hi } => {
                format!("forall x, {lo} <= x <= {hi} -> Proof.Spec.{f} s x = Proof.Spec.{f} t x")
            }
            FieldBounds::Plain | FieldBounds::Range2 { .. } => {
                format!("Proof.Spec.{f} s = Proof.Spec.{f} t")
            }
        },
        CoreFieldKind::Set2D => match bounds {
            FieldBounds::Range2 {
                outer_lo,
                outer_hi,
                inner_lo,
                inner_hi,
            } => format!(
                "forall x, {outer_lo} <= x <= {outer_hi} -> forall y, {inner_lo} <= y <= {inner_hi} -> Proof.Spec.{f} s x y = Proof.Spec.{f} t x y"
            ),
            FieldBounds::Plain | FieldBounds::Range1 { .. } => {
                format!("Proof.Spec.{f} s = Proof.Spec.{f} t")
            }
        },
    };
    format!(
        "Lemma {name} : forall s t : Proof.Spec.Node,\n\
           Proof.Spec.NodeOK s -> Proof.Spec.NodeOK t -> {concl}.\n\
         Proof.\n\
           intros s t Hs Ht; unfold Proof.Spec.NodeOK, UltraState.Majority.Member in *; cbn in *;\n\
           repeat match goal with H : _ /\\ _ |- _ => destruct H end;\n\
           try (intros; repeat match goal with\n\
             | H : forall _, _ |- _ => specialize (H _ ltac:(lia))\n\
             end);\n\
           first [ lia | congruence | tauto | reflexivity ].\n\
         Qed.\n"
    )
}
