// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Generates per-arm case emitters inside `src/bin/check.rs` with per-shard subterm sharing,
//! multi-file `Cases_<Arm>_<digits>.v` sharding above `CHUNK_SIZE`, and intensional
//! `UltraState.Finite.mem` proofs for `Set`-typed event arguments.

use std::fmt::Write as _;

use super::super::lemmas_emit::helpers::{format_z, rocq_raw_type, tuple_expr, tuple_type};
use crate::{FieldDomain, RustGenError};

pub(super) fn has_set_event_arg(ev_args: &[(String, FieldDomain)]) -> bool {
    ev_args
        .iter()
        .any(|(_, d)| matches!(d, FieldDomain::Set { .. }))
}

pub(super) fn append_shard_helpers(out: &mut String, has_plain_arm: bool) {
    out.push_str(
        "type InternedPlainRows = (Vec<(String, String)>, Vec<(String, String)>, Vec<String>);\n\n\
         fn intern_term(table: &mut std::collections::HashMap<String, usize>, defs: &mut Vec<(String, String)>, prefix: &str, ty: &str, expr: String) -> String {\n\
             if let Some(id) = table.get(&expr) {\n\
                 return format!(\"{prefix}{id}\");\n\
             }\n\
             let id = defs.len();\n\
             let name = format!(\"{prefix}{id}\");\n\
             defs.push((format!(\"{name} : {ty}\"), expr.clone()));\n\
             let _prev = table.insert(expr, id);\n\
             name\n\
         }\n\n\
         fn intern_plain_rows(cases: &[(String, String, String)]) -> InternedPlainRows {\n\
             let mut ntab = std::collections::HashMap::new();\n\
             let mut otab = std::collections::HashMap::new();\n\
             let mut ndefs = Vec::new();\n\
             let mut odefs = Vec::new();\n\
             let mut rows = Vec::with_capacity(cases.len());\n\
             for (ns, es, os) in cases {\n\
                 let nr = intern_term(&mut ntab, &mut ndefs, \"n\", \"Node\", ns.clone());\n\
                 let or = intern_term(&mut otab, &mut odefs, \"o\", \"NodeOut\", os.clone());\n\
                 rows.push(format!(\"(({nr}, {es}), {or})\"));\n\
             }\n\
             (ndefs, odefs, rows)\n\
         }\n\n",
    );
    if has_plain_arm {
        append_write_plain_cases_arm(out);
    }
}

fn append_write_plain_cases_arm(out: &mut String) {
    out.push_str(
        "fn write_plain_cases_arm(out_dir: &std::path::Path, arm: &str, cases: &[(String, String, String)]) {\n\
             if cases.len() <= CHUNK_SIZE {\n\
                 let (ndefs, odefs, rows) = intern_plain_rows(cases);\n\
                 let mut v = format!(\n\
                     \"From Stdlib Require Import ZArith List Bool.\\n\\\n\
                      From Proof Require Import Spec Names.\\n\\\n\
                      Import ListNotations.\\n\\\n\
                      Open Scope Z_scope.\\n\\\n\
                      Local Instance _inst : Constants := {SPEC_INSTANCE}.\\n\\n\"\n\
                 );\n\
                 for (sig, expr) in ndefs.into_iter().chain(odefs) {\n\
                     v.push_str(&format!(\"Local Definition {sig} := {expr}.\\n\"));\n\
                 }\n\
                 v.push_str(&format!(\"Definition cases_{arm} : list ((Node * Event) * NodeOut) := [\\n  {}\\n].\\n\\n\", rows.join(\";\\n  \")));\n\
                 v.push_str(&format!(\"Definition cases_{arm}_count : nat := length cases_{arm}.\\n\"));\n\
                 v.push_str(&format!(\"Lemma check_{arm}_all : forallb check_{arm} cases_{arm} = true.\\nProof. vm_compute. reflexivity. Qed.\\n\"));\n\
                 write_file(&out_dir.join(format!(\"Cases_{arm}.v\")), &v);\n\
                 return;\n\
             }\n\
             let mut imports = Vec::new();\n\
             let mut shard_lists = Vec::new();\n\
             let mut shard_checks = Vec::new();\n\
             for (idx, chunk) in cases.chunks(CHUNK_SIZE).enumerate() {\n\
                 let k = idx + 1;\n\
                 let mod_name = format!(\"Cases_{arm}_{k}\");\n\
                 let (ndefs, odefs, rows) = intern_plain_rows(chunk);\n\
                 let mut sv = format!(\n\
                     \"From Stdlib Require Import ZArith List Bool.\\n\\\n\
                      From Proof Require Import Spec Names.\\n\\\n\
                      Import ListNotations.\\n\\\n\
                      Open Scope Z_scope.\\n\\\n\
                      Local Instance _inst : Constants := {SPEC_INSTANCE}.\\n\\n\"\n\
                 );\n\
                 for (sig, expr) in ndefs.into_iter().chain(odefs) {\n\
                     sv.push_str(&format!(\"Local Definition {sig} := {expr}.\\n\"));\n\
                 }\n\
                 sv.push_str(&format!(\"Definition cases_{arm}_{k} : list ((Node * Event) * NodeOut) := [\\n  {}\\n].\\n\\n\", rows.join(\";\\n  \")));\n\
                 sv.push_str(&format!(\"Lemma check_{arm}_{k} : forallb check_{arm} cases_{arm}_{k} = true.\\nProof. vm_compute. reflexivity. Qed.\\n\"));\n\
                 write_file(&out_dir.join(format!(\"{mod_name}.v\")), &sv);\n\
                 imports.push(mod_name.clone());\n\
                 shard_lists.push(format!(\"{mod_name}.cases_{arm}_{k}\"));\n\
                 shard_checks.push(format!(\"{mod_name}.check_{arm}_{k}\"));\n\
             }\n\
             let v = format!(\n\
                 \"From Stdlib Require Import ZArith List Bool.\\n\\\n\
                  From Proof Require Import Spec Names.\\n\\\n\
                  From Proof Require Import {}.\\n\\\n\
                  Import ListNotations.\\n\\\n\
                  Open Scope Z_scope.\\n\\\n\
                  Local Instance _inst : Constants := {SPEC_INSTANCE}.\\n\\n\\\n\
                  Definition cases_{arm} : list ((Node * Event) * NodeOut) :=\\n  {}.\\n\\\n\
                  Definition cases_{arm}_count : nat := length cases_{arm}.\\n\\\n\
                  Lemma check_{arm}_all : forallb check_{arm} cases_{arm} = true.\\n\\\n\
                  Proof. unfold cases_{arm}. repeat rewrite forallb_app. rewrite {}. reflexivity. Qed.\\n\",\n\
                 imports.join(\" \"),\n\
                 shard_lists.join(\" ++ \"),\n\
                 shard_checks.join(\", \")\n\
             );\n\
             write_file(&out_dir.join(format!(\"Cases_{arm}.v\")), &v);\n\
         }\n\n",
    );
}

pub(super) fn emit_arm_writer(
    out: &mut String,
    arm: &str,
    ev_args: &[(String, FieldDomain)],
    multi_variant: bool,
) -> Result<(), RustGenError> {
    if has_set_event_arg(ev_args) {
        emit_raw_arm_writer(out, arm, ev_args, multi_variant);
    } else {
        emit_plain_arm_writer(out, arm);
    }
    Ok(())
}

fn emit_plain_arm_writer(out: &mut String, arm: &str) {
    let _w = writeln!(
        out,
        "    write_plain_cases_arm(out_dir, \"{arm}\", &cases);\n}}\n"
    );
}

fn raw_arg_meta(
    ev_args: &[(String, FieldDomain)],
) -> (String, String, String, String, String, String) {
    let mut raw_tys = Vec::with_capacity(ev_args.len());
    let mut pat_vars = Vec::with_capacity(ev_args.len());
    let mut ev_call_args = Vec::with_capacity(ev_args.len());
    let mut subseq_checks = Vec::new();
    let mut subset_props = Vec::new();
    let mut match_vars = Vec::with_capacity(ev_args.len());
    for (i, (_, dom)) in ev_args.iter().enumerate() {
        let pv = format!("ra_{i}");
        pat_vars.push(pv.clone());
        match dom {
            FieldDomain::Set { lo, hi } => {
                raw_tys.push("list Z".to_owned());
                ev_call_args.push(format!("(mem {pv})"));
                subseq_checks.push(format!(
                    "subseq_of {pv} (zr {} {})",
                    format_z(*lo),
                    format_z(*hi)
                ));
                let mv = format!("ev_{i}");
                subset_props.push(format!(
                    "SubsetOf (zr {} {}) {mv}",
                    format_z(*lo),
                    format_z(*hi)
                ));
                match_vars.push(mv);
            }
            FieldDomain::IntRange { .. }
            | FieldDomain::Bool
            | FieldDomain::Enum(_)
            | FieldDomain::Record(_)
            | FieldDomain::OptRecord { .. }
            | FieldDomain::Inductive(_)
            | FieldDomain::Fun { .. }
            | FieldDomain::Set2D { .. }
            | FieldDomain::Seq { .. }
            | FieldDomain::Table { .. } => {
                raw_tys.push(rocq_raw_type(dom));
                ev_call_args.push(pv);
                match_vars.push("_".to_owned());
            }
        }
    }
    (
        tuple_type(&raw_tys),
        tuple_expr(&pat_vars),
        ev_call_args.join(" "),
        subseq_checks.join(" && "),
        subset_props.join(" /\\ "),
        match_vars.join(" "),
    )
}

fn emit_raw_arm_writer(
    out: &mut String,
    arm: &str,
    ev_args: &[(String, FieldDomain)],
    multi_variant: bool,
) {
    let (raw_ty, raw_pat, ev_args_app, subseq_bool, subset_prop, ev_match_vars) =
        raw_arg_meta(ev_args);
    let wildcard = if multi_variant { " | _ => False" } else { "" };
    emit_raw_single_branch(
        out,
        arm,
        &raw_ty,
        &raw_pat,
        &ev_args_app,
        &subseq_bool,
        &subset_prop,
        &ev_match_vars,
        wildcard,
    );
    emit_raw_sharded_branch(
        out,
        arm,
        &raw_ty,
        &raw_pat,
        &ev_args_app,
        &subseq_bool,
        &subset_prop,
        &ev_match_vars,
        wildcard,
    );
}

#[expect(
    clippy::too_many_arguments,
    reason = "formats single-file raw arm writer with precomputed Gallina type, pattern, and lemma fragments"
)]
fn emit_raw_single_branch(
    out: &mut String,
    arm: &str,
    raw_ty: &str,
    raw_pat: &str,
    ev_args_app: &str,
    subseq_bool: &str,
    subset_prop: &str,
    ev_match_vars: &str,
    wildcard: &str,
) {
    let _w = writeln!(
        out,
        "    if cases.len() <= CHUNK_SIZE {{\n\
             let (ndefs, odefs, rows) = intern_plain_rows(&cases);\n\
             let mut v = format!(\n\
                 \"From Stdlib Require Import ZArith List Bool.\\n\\\n\
                  From UltraState Require Import Ranges Majority Finite.\\n\\\n\
                  From UltraStep Require Import Cover.\\n\\\n\
                  From Proof Require Import Spec Names.\\n\\\n\
                  Import ListNotations.\\n\\\n\
                  Open Scope Z_scope.\\n\\\n\
                  Local Instance _inst : Constants := {{SPEC_INSTANCE}}.\\n\\n\"\n\
             );\n\
             for (sig, expr) in ndefs.into_iter().chain(odefs) {{\n\
                 v.push_str(&format!(\"Local Definition {{sig}} := {{expr}}.\\n\"));\n\
             }}\n\
             v.push_str(&format!(\"Definition raw_cases_{arm} : list ((Node * ({raw_ty})) * NodeOut) := [\\n  {{}}\\n].\\n\\n\", rows.join(\";\\n  \")));\n\
             v.push_str(\"Definition cases_{arm} : list ((Node * Event) * NodeOut) :=\\n  map (fun '((s, {raw_pat}), r) => ((s, {arm} {ev_args_app}), r)) raw_cases_{arm}.\\n\");\n\
             v.push_str(\"Definition cases_{arm}_count : nat := length cases_{arm}.\\n\");\n\
             v.push_str(\"Lemma raw_sets_ok_{arm} : forallb (fun '((_, {raw_pat}), _) => {subseq_bool}) raw_cases_{arm} = true.\\nProof. vm_compute. reflexivity. Qed.\\n\");\n\
             v.push_str(\"Lemma events_ok_{arm} : Forall (fun e => match snd (fst e) with {arm} {ev_match_vars} => {subset_prop}{wildcard} end) cases_{arm}.\\n\\\n\
                         Proof. unfold cases_{arm}. apply Forall_map, Forall_forall. intros [[s {raw_pat}] r] Hin. pose proof (proj1 (forallb_forall _ raw_cases_{arm}) raw_sets_ok_{arm} _ Hin) as Hraw. simpl in Hraw. repeat (apply andb_true_iff in Hraw; destruct Hraw). cbn [fst snd]. repeat split; apply subset_of_subseq; assumption. Qed.\\n\");\n\
             v.push_str(\"Lemma check_{arm}_all : forallb check_{arm} cases_{arm} = true.\\nProof. vm_compute. reflexivity. Qed.\\n\");\n\
             write_file(&out_dir.join(\"Cases_{arm}.v\"), &v);\n\
             return;\n\
         }}"
    );
}

#[expect(
    clippy::too_many_arguments,
    reason = "formats sharded raw arm writer with precomputed Gallina type, pattern, and lemma fragments"
)]
fn emit_raw_sharded_branch(
    out: &mut String,
    arm: &str,
    raw_ty: &str,
    raw_pat: &str,
    ev_args_app: &str,
    subseq_bool: &str,
    subset_prop: &str,
    ev_match_vars: &str,
    wildcard: &str,
) {
    let _w = writeln!(
        out,
        "    let mut imports = Vec::new();\n\
         let mut shard_lists = Vec::new();\n\
         let mut shard_checks = Vec::new();\n\
         let mut shard_events = Vec::new();\n\
         for (idx, chunk) in cases.chunks(CHUNK_SIZE).enumerate() {{\n\
             let k = idx + 1;\n\
             let mod_name = format!(\"Cases_{arm}_{{k}}\");\n\
             let (ndefs, odefs, rows) = intern_plain_rows(chunk);\n\
             let mut sv = format!(\n\
                 \"From Stdlib Require Import ZArith List Bool.\\n\\\n\
                  From UltraState Require Import Ranges Majority Finite.\\n\\\n\
                  From UltraStep Require Import Cover.\\n\\\n\
                  From Proof Require Import Spec Names.\\n\\\n\
                  Import ListNotations.\\n\\\n\
                  Open Scope Z_scope.\\n\\\n\
                  Local Instance _inst : Constants := {{SPEC_INSTANCE}}.\\n\\n\"\n\
             );\n\
             for (sig, expr) in ndefs.into_iter().chain(odefs) {{\n\
                 sv.push_str(&format!(\"Local Definition {{sig}} := {{expr}}.\\n\"));\n\
             }}\n\
             sv.push_str(&format!(\"Definition raw_cases_{arm}_{{k}} : list ((Node * ({raw_ty})) * NodeOut) := [\\n  {{}}\\n].\\n\\n\", rows.join(\";\\n  \")));\n\
             sv.push_str(&format!(\"Definition cases_{arm}_{{k}} : list ((Node * Event) * NodeOut) :=\\n  map (fun '((s, {raw_pat}), r) => ((s, {arm} {ev_args_app}), r)) raw_cases_{arm}_{{k}}.\\n\"));\n\
             sv.push_str(&format!(\"Lemma raw_sets_ok_{arm}_{{k}} : forallb (fun '((_, {raw_pat}), _) => {subseq_bool}) raw_cases_{arm}_{{k}} = true.\\nProof. vm_compute. reflexivity. Qed.\\n\"));\n\
             sv.push_str(&format!(\"Lemma events_ok_{arm}_{{k}} : Forall (fun e => match snd (fst e) with {arm} {ev_match_vars} => {subset_prop}{wildcard} end) cases_{arm}_{{k}}.\\n\\\n\
                         Proof. unfold cases_{arm}_{{k}}. apply Forall_map, Forall_forall. intros [[s {raw_pat}] r] Hin. pose proof (proj1 (forallb_forall _ raw_cases_{arm}_{{k}}) raw_sets_ok_{arm}_{{k}} _ Hin) as Hraw. simpl in Hraw. repeat (apply andb_true_iff in Hraw; destruct Hraw). cbn [fst snd]. repeat split; apply subset_of_subseq; assumption. Qed.\\n\"));\n\
             sv.push_str(&format!(\"Lemma check_{arm}_{{k}} : forallb check_{arm} cases_{arm}_{{k}} = true.\\nProof. vm_compute. reflexivity. Qed.\\n\"));\n\
             write_file(&out_dir.join(format!(\"{{mod_name}}.v\")), &sv);\n\
             imports.push(mod_name.clone());\n\
             shard_lists.push(format!(\"{{mod_name}}.cases_{arm}_{{k}}\"));\n\
             shard_checks.push(format!(\"{{mod_name}}.check_{arm}_{{k}}\"));\n\
             shard_events.push(format!(\"exact {{mod_name}}.events_ok_{arm}_{{k}}\"));\n\
         }}\n\
         let v = format!(\n\
             \"From Stdlib Require Import ZArith List Bool.\\n\\\n\
              From UltraState Require Import Ranges Majority Finite.\\n\\\n\
              From Proof Require Import Spec Names.\\n\\\n\
              From Proof Require Import {{}}.\\n\\\n\
              Import ListNotations.\\n\\\n\
              Open Scope Z_scope.\\n\\\n\
              Local Instance _inst : Constants := {{SPEC_INSTANCE}}.\\n\\n\\\n\
              Definition cases_{arm} : list ((Node * Event) * NodeOut) :=\\n  {{}}.\\n\\\n\
              Definition cases_{arm}_count : nat := length cases_{arm}.\\n\\\n\
              Lemma check_{arm}_all : forallb check_{arm} cases_{arm} = true.\\n\\\n\
              Proof. unfold cases_{arm}. repeat rewrite forallb_app. rewrite {{}}. reflexivity. Qed.\\n\\\n\
              Lemma events_ok_{arm} : Forall (fun e => match snd (fst e) with {arm} {ev_match_vars} => {subset_prop}{wildcard} end) cases_{arm}.\\n\\\n\
              Proof. unfold cases_{arm}. repeat (apply Forall_app; split); [ {{}} ]. Qed.\\n\",\n\
             imports.join(\" \"),\n\
             shard_lists.join(\" ++ \"),\n\
             shard_checks.join(\", \"),\n\
             shard_events.join(\" | \")\n\
         );\n\
         write_file(&out_dir.join(\"Cases_{arm}.v\"), &v);\n\
         }}\n\n"
    );
}
