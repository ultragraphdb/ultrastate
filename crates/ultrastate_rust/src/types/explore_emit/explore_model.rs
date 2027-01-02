// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Emits `local_events`, `msg_to`, optional `still_at`/`is_still_state`, `Model`, optional
//! `Covering`, and runner entrypoints into `src/bin/check/explore.rs`.

use std::collections::BTreeSet;

use super::{int_rust_ty, rust_ident, set_bits_rust_ty, to_i64_expr};
use crate::{
    ClusterSchema, CoreDomains, CoreList, CoreShape, FieldDomain, RustGenError, StillMode,
};

pub(super) fn emit_local_events_fn(
    out: &mut String,
    crate_name: &str,
    shape: &CoreShape,
    domains: &CoreDomains,
) -> Result<(), RustGenError> {
    out.push_str(&format!(
        "pub(crate) fn local_events() -> Vec<{crate_name}::Event> {{\n\
             let mut evs = Vec::new();\n"
    ));
    let arrival_names: BTreeSet<&str> = shape.event_map().values().map(String::as_str).collect();
    for v in shape.event().variants() {
        let arm = v.name();
        if arrival_names.contains(arm) {
            continue;
        }
        let snake = crate::to_snake_case(arm);
        let args = domains.event_args(arm).unwrap_or(&[]);
        if args.is_empty() {
            out.push_str(&format!("    evs.push({crate_name}::Event::{snake}());\n"));
            continue;
        }
        let mut indent = 1usize;
        let mut call_args = Vec::new();
        for (i, (_, adom)) in args.iter().enumerate() {
            let var = format!("a{i}");
            let iter_expr = local_arg_iter_expr(crate_name, adom, domains)?;
            out.push_str(&format!(
                "{}for {var} in {iter_expr} {{\n",
                "    ".repeat(indent)
            ));
            indent += 1;
            call_args.push(var);
        }
        out.push_str(&format!(
            "{}if let Some(ev) = {crate_name}::Event::{snake}({}) {{ evs.push(ev); }}\n",
            "    ".repeat(indent),
            call_args.join(", ")
        ));
        while indent > 1 {
            indent -= 1;
            out.push_str(&format!("{}}}\n", "    ".repeat(indent)));
        }
    }
    out.push_str("    evs\n}\n\n");
    Ok(())
}

fn local_arg_iter_expr(
    crate_name: &str,
    dom: &FieldDomain,
    domains: &CoreDomains,
) -> Result<String, RustGenError> {
    match dom {
        FieldDomain::IntRange { lo, hi, extra } => {
            let rty = int_rust_ty(domains);
            let base = if let Some(c) = extra.filter(|c| *c < *lo || *c > *hi) {
                format!("std::iter::once({c}_i64).chain({lo}_i64..={hi}_i64)")
            } else {
                format!("({lo}_i64..={hi}_i64)")
            };
            if rty == "i64" {
                Ok(base)
            } else {
                Ok(format!("{base}.filter_map(|x| {rty}::try_from(x).ok())"))
            }
        }
        FieldDomain::Bool => Ok("[false, true]".to_owned()),
        FieldDomain::Enum(name) => {
            let vars = domains
                .all_enums()
                .get(name)
                .ok_or_else(|| RustGenError::at(name, "missing enum"))?;
            let items: Vec<String> = vars
                .iter()
                .map(|v| {
                    format!(
                        "{crate_name}::{name}::{}",
                        domains.names().rust_variant(name, v)
                    )
                })
                .collect();
            Ok(format!("[{}]", items.join(", ")))
        }
        FieldDomain::Set { lo, hi } => {
            let w = usize::try_from((hi - lo + 1).max(0)).unwrap_or(0);
            if w >= 64 {
                return Err(RustGenError::at(
                    "local_events",
                    format!("Set width {w} exceeds 64-bit local event enumeration"),
                ));
            }
            let max_mask = 1u64
                .checked_shl(u32::try_from(w).unwrap_or(0))
                .ok_or_else(|| RustGenError::at("local_events", "Set mask width overflow"))?;
            let bty = set_bits_rust_ty(domains);
            Ok(format!(
                "(0_u64..{max_mask}_u64).filter_map(|m| {bty}::try_from(m).ok().and_then(|bits| {crate_name}::Set::try_new(bits, {w})))"
            ))
        }
        FieldDomain::Record(_)
        | FieldDomain::OptRecord { .. }
        | FieldDomain::Inductive(_)
        | FieldDomain::Fun { .. }
        | FieldDomain::Set2D { .. }
        | FieldDomain::Seq { .. }
        | FieldDomain::Table { .. } => Err(RustGenError::at(
            "local_events",
            "unsupported local event argument domain in explorer",
        )),
    }
}

pub(super) fn emit_to_of_fn(
    out: &mut String,
    crate_name: &str,
    shape: &CoreShape,
    domains: &CoreDomains,
) -> Result<(), RustGenError> {
    let Some(msg) = shape.message() else {
        return Ok(());
    };
    let msg_vars = domains.all_inductives().get("Message");
    out.push_str(&format!(
        "pub(crate) fn msg_to(m: {crate_name}::Message) -> i64 {{\n    match m.case() {{\n"
    ));
    for v in msg.variants() {
        let rv = domains.names().rust_variant("Message", v.name());
        let first = v
            .params()
            .first()
            .ok_or_else(|| RustGenError::at(v.name(), "message constructor needs recipient arg"))?;
        let rf = domains
            .names()
            .rust_variant_arg("Message", v.name(), first.name());
        let first_dom = msg_vars
            .and_then(|vs| {
                vs.iter()
                    .find(|(n, _)| n == v.name())
                    .map(|(_, a)| a.as_slice())
            })
            .or_else(|| {
                shape
                    .event_map()
                    .get(v.name())
                    .and_then(|ev| domains.event_args(ev))
            })
            .and_then(|a| a.first())
            .map_or(
                &FieldDomain::IntRange {
                    lo: 0,
                    hi: 0,
                    extra: None,
                },
                |(_, d)| d,
            );
        let val = to_i64_expr(&rf, first_dom, domains);
        let pat = if v.params().len() == 1 {
            format!("{{ {rf} }}")
        } else {
            format!("{{ {rf}, .. }}")
        };
        out.push_str(&format!(
            "        {crate_name}::MessageCase::{rv} {pat} => {val},\n"
        ));
    }
    out.push_str("    }\n}\n\n");
    Ok(())
}

pub(super) fn emit_still_fn(
    out: &mut String,
    crate_name: &str,
    schema: &ClusterSchema,
    core_list: &CoreList,
    single_out: bool,
) {
    if core_list.cluster().still_mode() != Some(&StillMode::Computed) {
        out.push_str("pub(crate) fn is_still_state(_sx: &ClusterState) -> bool { true }\n\n");
        return;
    }
    let mut checks = Vec::new();
    for hist in schema.histories() {
        let rn = rust_ident(hist.name());
        checks.push(format!(
            "if update_hist_{rn}(sx, p, ev, res) != sx.{rn} {{ return false; }}"
        ));
    }
    let out_check = if single_out {
        "match res.out() { Some(m) => sx.net.binary_search(&m).is_ok(), None => true }"
    } else {
        "res.out().as_slice().iter().all(|m| sx.net.binary_search(m).is_ok())"
    };
    out.push_str(&format!(
        "pub(crate) fn still_at(sx: &ClusterState, p: i64, ev: {crate_name}::Event) -> bool {{\n\
             let old = node_at(&sx.nodes, p);\n\
             let res = {crate_name}::step(old, ev);\n\
             let quiet = res.node() == old && {out_check};\n\
             if !quiet {{ return true; }}\n\
             {}\n\
             true\n}}\n\n\
         pub(crate) fn is_still_state(sx: &ClusterState) -> bool {{\n\
             let locals = local_events();\n\
             for p in 0..NODE_COUNT {{\n\
                 let pi = i64::try_from(p).unwrap_or(0);\n\
                 for &ev in &locals {{\n\
                     if !still_at(sx, pi, ev) {{ return false; }}\n\
                 }}\n\
                 for &m in &sx.net {{\n\
                     if msg_to(m) == pi && !still_at(sx, pi, {crate_name}::Event::of_message(m)) {{\n\
                         return false;\n\
                     }}\n\
                 }}\n\
             }}\n\
             true\n}}\n\n",
        checks.join("\n    ")
    ));
}

fn build_model_parts(
    schema: &ClusterSchema,
    decided_props: &[String],
    single_out: bool,
    is_covering: bool,
) -> (String, String, String, &'static str) {
    let mut hist_assigns = Vec::new();
    let mut hist_changed = Vec::new();
    for hist in schema.histories() {
        let rn = rust_ident(hist.name());
        hist_assigns.push(format!(
            "        next.{rn} = update_hist_{rn}(last_state, pi, action.event, res);"
        ));
        hist_changed.push(format!("next.{rn} != last_state.{rn}"));
    }
    let quiet_cond = if is_covering || hist_changed.is_empty() {
        "res.node() == old && !added".to_owned()
    } else {
        format!(
            "res.node() == old && !added && !({})",
            hist_changed.join(" || ")
        )
    };
    let prop_decls: Vec<String> = decided_props
        .iter()
        .map(|p| {
            format!(
                "            Property::always(\"{p}\", |_, s| prop_{}(s)),",
                rust_ident(p)
            )
        })
        .collect();
    let msg_loop = if single_out {
        "if let Some(m) = res.out() { if insert_msg(&mut net, m) { added = true; } }"
    } else {
        "for &m in res.out().as_slice() { if insert_msg(&mut net, m) { added = true; } }"
    };
    (
        hist_assigns.join("\n"),
        quiet_cond,
        prop_decls.join("\n"),
        msg_loop,
    )
}

pub(super) fn emit_model_impl(
    out: &mut String,
    crate_name: &str,
    schema: &ClusterSchema,
    decided_props: &[String],
    single_out: bool,
    is_covering: bool,
) {
    let (hist_assigns, quiet_cond, prop_decls, msg_loop) =
        build_model_parts(schema, decided_props, single_out, is_covering);
    out.push_str(&format!(
        "#[derive(Clone, Debug)]\n\
         pub(crate) struct ClusterModel;\n\n\
         impl Model for ClusterModel {{\n\
             type State = ClusterState;\n\
             type Action = ClusterAction;\n\n\
             fn init_states(&self) -> Vec<Self::State> {{ vec![initial_state()] }}\n\n\
             fn actions(&self, state: &Self::State, actions: &mut Vec<Self::Action>) {{\n\
                 let locals = local_events();\n\
                 for proc in 0..NODE_COUNT {{\n\
                     let pi = i64::try_from(proc).unwrap_or(0);\n\
                     for &event in &locals {{\n\
                         actions.push(ClusterAction {{ proc, event }});\n\
                     }}\n\
                     for &m in &state.net {{\n\
                         if msg_to(m) == pi {{\n\
                             actions.push(ClusterAction {{ proc, event: {crate_name}::Event::of_message(m) }});\n\
                         }}\n\
                     }}\n\
                 }}\n\
             }}\n\n\
             fn next_state(&self, last_state: &Self::State, action: Self::Action) -> Option<Self::State> {{\n\
                 let old = last_state.nodes[action.proc];\n\
                 let res = {crate_name}::step(old, action.event);\n\
                 let mut net = last_state.net.clone();\n\
                 let mut added = false;\n\
                 {msg_loop}\n\
                 let pi = i64::try_from(action.proc).unwrap_or(0);\n\
                 let mut next = last_state.clone();\n\
                 next.nodes[action.proc] = res.node();\n\
                 next.net = net;\n{hist_assigns}\n\
                 if {quiet_cond} {{ return None; }}\n\
                 Some(next)\n\
             }}\n\n\
             fn properties(&self) -> Vec<Property<Self>> {{\n\
                 vec![\n{prop_decls}\n        ]\n\
             }}\n\
         }}\n\n"
    ));
}

pub(super) fn emit_covering_impl(out: &mut String, schema: &ClusterSchema, core_list: &CoreList) {
    let mut ctrl_assigns = Vec::new();
    for hist in schema.histories() {
        let rn = rust_ident(hist.name());
        ctrl_assigns.push(format!("            {rn}: state.{rn}.clone(),"));
    }
    let preserved: Vec<String> = core_list
        .cluster()
        .covered()
        .iter()
        .map(|p| format!("\"{p}\""))
        .collect();
    out.push_str(&format!(
        "impl Covering for ClusterModel {{\n\
             type Control = ClusterControl;\n\n\
             fn control(&self, state: &Self::State) -> Self::Control {{\n\
                 ClusterControl {{\n\
                     nodes: state.nodes,\n{}\n        }}\n\
             }}\n\n\
             fn covers(&self, covering: &Self::State, covered: &Self::State) -> bool {{\n\
                 covered.net.iter().all(|m| covering.net.binary_search(m).is_ok())\n\
             }}\n\n\
             fn rank(&self, state: &Self::State) -> usize {{ state.net.len() }}\n\n\
             fn is_still(&self, state: &Self::State) -> bool {{ is_still_state(state) }}\n\n\
             fn preserved(&self) -> Vec<&'static str> {{ vec![{}] }}\n\
         }}\n\n",
        ctrl_assigns.join("\n"),
        preserved.join(", ")
    ));
}

fn emit_search_body(out: &mut String, is_covering: bool) {
    if is_covering {
        out.push_str(
            "    let report = CoveringSearch::new(model.clone()).threads(1).run().map_err(|e| format!(\"covering search failed: {e}\"))?;\n\
                 report.verify(&model).map_err(|e| format!(\"covering verify failed: {e}\"))?;\n\
                 println!(\"{report}\");\n\
                 let raw = report.to_string();\n\
                 let sweep = strip_sec(&raw);\n\
                 let violated: Vec<String> = report.violations().iter().map(|(n, _)| (*n).to_owned()).collect();\n\
                 Ok((report.kept().to_vec(), sweep, violated))\n\
             }\n\n\
             fn strip_sec(report: &str) -> String {\n\
                 let mut lines = Vec::new();\n\
                 for line in report.lines() {\n\
                     if let Some(pos) = line.find(\", sec=\") {\n\
                         lines.push(line[..pos].to_owned());\n\
                     } else {\n\
                         lines.push(line.to_owned());\n\
                     }\n\
                 }\n\
                 lines.join(\"\\n\")\n\
             }\n\n",
        );
    } else {
        out.push_str(
            "    let kept: Arc<Mutex<Vec<ClusterState>>> = Arc::new(Mutex::new(Vec::new()));\n\
                 let obs_kept = Arc::clone(&kept);\n\
                 let checker = model.checker().threads(1).observer(move |s: &ClusterState, _a: &[ClusterAction]| {\n\
                     if let Ok(mut g) = obs_kept.lock() { g.push(s.clone()); }\n\
                 }).spawn_bfs().join();\n\
                 let receipt = checker.outcome().map_err(|e| format!(\"full search failed: {e}\"))?;\n\
                 let sweep = format!(\"states={}, events={}, steps={}, depth={}\", receipt.states(), receipt.events(), receipt.steps(), receipt.depth());\n\
                 println!(\"{receipt}\");\n\
                 let violated: Vec<String> = checker.discoveries().keys().map(|k| (*k).to_owned()).collect();\n\
                 let states = kept.lock().map_err(|_| \"observer lock poisoned\".to_owned())?.clone();\n\
                 Ok((states, sweep, violated))\n\
             }\n\n",
        );
    }
}

pub(super) fn emit_run_fns(out: &mut String, is_covering: bool, core_list: &CoreList) {
    let search_str = if is_covering { "covering" } else { "full" };
    let mut cond_lines = Vec::new();
    if is_covering {
        cond_lines.push("conditions Next_covers".to_owned());
        for p in core_list.cluster().covered() {
            cond_lines.push(format!("covered {p} {p}_covered"));
        }
    }
    let cond_arr: Vec<String> = cond_lines.iter().map(|s| format!("\"{s}\"")).collect();
    out.push_str(&format!(
        "pub(crate) const SEARCH_MODE: &str = \"{search_str}\";\n\
         pub(crate) const CONDITION_LINES: &[&str] = &[{}];\n\n\
         pub(crate) fn run_explore() -> Result<(Vec<ClusterState>, String, Vec<String>), String> {{\n\
             let model = ClusterModel;\n",
        cond_arr.join(", ")
    ));
    emit_search_body(out, is_covering);
    out.push_str(
        "pub(crate) fn run_states(dir: &Path, per_file: usize) -> Result<(), String> {\n\
             let model = ClusterModel;\n\
             let (kept, sweep, violated) = run_explore()?;\n\
             states_emit::write_all(&model, dir, &kept, per_file, &sweep, &violated)?;\n\
             states_read::verify_all(&model, dir, &kept, per_file)\n\
         }\n\n\
         pub(crate) fn run_read(dir: &Path, per_file: usize) -> Result<(), String> {\n\
             let model = ClusterModel;\n\
             let (kept, _sweep, _violated) = run_explore()?;\n\
             states_read::verify_all(&model, dir, &kept, per_file)\n\
         }\n\n\
         pub(crate) fn eval_truths(sx: &ClusterState) -> Vec<bool> {\n\
             let model = ClusterModel;\n\
             model.properties().iter().map(|p| p.holds(&model, sx)).collect()\n\
         }\n\n\
         pub(crate) fn dedup_successors(model: &ClusterModel, sx: &ClusterState) -> (usize, Vec<(ClusterAction, ClusterState)>) {\n\
             let steps = model.next_steps(sx);\n\
             let total = steps.len();\n\
             let mut seen: BTreeSet<ClusterState> = BTreeSet::new();\n\
             let mut unique = Vec::new();\n\
             for (act, nxt) in steps {\n\
                 if seen.insert(nxt.clone()) {\n\
                     unique.push((act, nxt));\n\
                 }\n\
             }\n\
             (total, unique)\n\
         }\n",
    );
}
