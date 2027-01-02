// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Generates `src/bin/check/states_read.rs` (`#![cfg(feature = "explore")]`) parsing `Start.v`,
//! `States_<k>.v`, and `states.txt` back through checked core constructors and enforcing all 6
//! read-back invariants.

use super::states_read_parse::emit_value_parsers;
use super::{rust_ident, HEADER};
use crate::{
    ClusterSchema, CoreDomains, CoreList, CoreShape, PrintedCluster, PrintedSpec, RustGenError,
    SearchMode,
};

pub(super) fn emit_states_read_rs(
    crate_name: &str,
    spec: &PrintedSpec,
    cluster: &PrintedCluster,
    shape: &CoreShape,
    domains: &CoreDomains,
    schema: &ClusterSchema,
    core_list: &CoreList,
) -> Result<String, RustGenError> {
    let is_covering = core_list.cluster().search_mode() == Some(SearchMode::Covering);
    let mut out = String::from(HEADER);
    if is_covering {
        out.push_str(
            "//! Parses `Start.v`, `States_<k>.v`, and `states.txt` back through checked core\n\
             //! constructors and enforces all 6 read-back invariants.\n\n\
             use std::collections::{BTreeMap, BTreeSet, HashMap};\n\
             use std::fs;\n\
             use std::path::Path;\n\
             use ultrastate_sweep::{Covering, Model};\n\n\
             use crate::explore::{self, ClusterControl, ClusterModel, ClusterState, NODE_COUNT};\n\n",
        );
    } else {
        out.push_str(
            "//! Parses `Start.v`, `States_<k>.v`, and `states.txt` back through checked core\n\
             //! constructors and enforces all 6 read-back invariants.\n\n\
             use std::collections::{BTreeMap, BTreeSet};\n\
             use std::fs;\n\
             use std::path::Path;\n\
             use ultrastate_sweep::Model;\n\n\
             use crate::explore::{self, ClusterModel, ClusterState, NODE_COUNT};\n\n",
        );
    }
    out.push_str(
        "#[derive(Clone, Debug)]\n\
         enum Sexpr {\n\
             Atom(String),\n\
             List(Vec<Sexpr>),\n\
         }\n\n\
         type ParsedCase = (ClusterState, Vec<ClusterState>, Vec<bool>);\n\n",
    );
    emit_parser_helpers(&mut out);
    emit_value_parsers(&mut out, crate_name, spec, cluster, shape, domains, schema);
    emit_state_and_change_parsers(&mut out, crate_name, schema);
    emit_verify_all(&mut out, is_covering);
    Ok(out)
}

fn emit_parser_helpers(out: &mut String) {
    emit_tokenizer_and_defs(out);
    emit_value_prim_parsers(out);
}

fn emit_tokenizer_and_defs(out: &mut String) {
    out.push_str(
        "fn tokenize(src: &str) -> Vec<String> {\n\
             let mut out = Vec::new();\n\
             let bytes = src.as_bytes();\n\
             let mut i = 0usize;\n\
             while i < bytes.len() {\n\
                 if bytes[i] == b'(' && i + 1 < bytes.len() && bytes[i + 1] == b'*' {\n\
                     i += 2;\n\
                     let mut depth = 1usize;\n\
                     while i + 1 < bytes.len() && depth > 0 {\n\
                         if bytes[i] == b'(' && bytes[i + 1] == b'*' { depth += 1; i += 2; }\n\
                         else if bytes[i] == b'*' && bytes[i + 1] == b')' { depth -= 1; i += 2; }\n\
                         else { i += 1; }\n\
                     }\n\
                     continue;\n\
                 }\n\
                 let b = bytes[i];\n\
                 if b.is_ascii_whitespace() { i += 1; continue; }\n\
                 if b == b'(' || b == b')' || b == b'.' { out.push(String::from(char::from(b))); i += 1; continue; }\n\
                 let start = i;\n\
                 while i < bytes.len() && !bytes[i].is_ascii_whitespace() && bytes[i] != b'(' && bytes[i] != b')' && bytes[i] != b'.' { i += 1; }\n\
                 out.push(src[start..i].to_owned());\n\
             }\n\
             out\n}\n\n\
         fn parse_sexpr(toks: &[String], pos: &mut usize) -> Result<Sexpr, String> {\n\
             let tok = toks.get(*pos).ok_or_else(|| \"unexpected EOF\".to_owned())?;\n\
             *pos += 1;\n\
             if tok != \"(\" { return Ok(Sexpr::Atom(tok.clone())); }\n\
             let mut items = Vec::new();\n\
             while toks.get(*pos).map(String::as_str) != Some(\")\") {\n\
                 if *pos >= toks.len() { return Err(\"unclosed `(`\".to_owned()); }\n\
                 items.push(parse_sexpr(toks, pos)?);\n\
             }\n\
             *pos += 1;\n\
             Ok(Sexpr::List(items))\n}\n\n\
         fn parse_defs(src: &str) -> Result<BTreeMap<String, Sexpr>, String> {\n\
             let toks = tokenize(src);\n\
             let mut defs = BTreeMap::new();\n\
             let mut i = 0usize;\n\
             while i < toks.len() {\n\
                 if toks[i] == \"Definition\" {\n\
                     let name = toks.get(i + 1).ok_or_else(|| \"missing def name\".to_owned())?.clone();\n\
                     i += 2;\n\
                     while i < toks.len() && toks[i] != \":=\" { i += 1; }\n\
                     i += 1;\n\
                     let expr = parse_sexpr(&toks, &mut i)?;\n\
                     if defs.insert(name.clone(), expr).is_some() {\n\
                         return Err(format!(\"duplicate Definition `{name}`\"));\n\
                     }\n\
                 }\n\
                 i += 1;\n\
             }\n\
             Ok(defs)\n}\n\n",
    );
}

fn emit_value_prim_parsers(out: &mut String) {
    out.push_str(
        "fn resolve<'a>(defs: &'a BTreeMap<String, Sexpr>, expr: &'a Sexpr) -> &'a Sexpr {\n\
             let mut cur = expr;\n\
             let mut steps = 0usize;\n\
             while let Sexpr::Atom(a) = cur {\n\
                 if steps > defs.len() { break; }\n\
                 match defs.get(a) { Some(next) => { cur = next; steps += 1; }, None => break }\n\
             }\n\
             cur\n}\n\n\
         fn parse_z(defs: &BTreeMap<String, Sexpr>, expr: &Sexpr) -> Result<i64, String> {\n\
             match resolve(defs, expr) {\n\
                 Sexpr::Atom(a) => a.parse::<i64>().map_err(|_| format!(\"bad int `{a}`\")),\n\
                 Sexpr::List(xs) if xs.len() == 1 => parse_z(defs, &xs[0]),\n\
                 other @ Sexpr::List(_) => Err(format!(\"expected int, got {other:?}\")),\n\
             }\n}\n\n\
         fn parse_b(defs: &BTreeMap<String, Sexpr>, expr: &Sexpr) -> Result<bool, String> {\n\
             match resolve(defs, expr) {\n\
                 Sexpr::Atom(a) if a == \"true\" => Ok(true),\n\
                 Sexpr::Atom(a) if a == \"false\" => Ok(false),\n\
                 other @ (Sexpr::Atom(_) | Sexpr::List(_)) => Err(format!(\"expected bool, got {other:?}\")),\n\
             }\n}\n\n\
         fn is_nil_atom(defs: &BTreeMap<String, Sexpr>, expr: &Sexpr) -> bool {\n\
             matches!(resolve(defs, expr), Sexpr::Atom(a) if a == \"nil\" || (a.starts_with('N') && a.ends_with('\\'')))\n\
         }\n\n\
         fn parse_cons_list<T, F>(defs: &BTreeMap<String, Sexpr>, expr: &Sexpr, mut item_fn: F) -> Result<Vec<T>, String>\n\
         where F: FnMut(&Sexpr) -> Result<T, String> {\n\
             let mut out = Vec::new();\n\
             let mut cur = resolve(defs, expr);\n\
             loop {\n\
                 if is_nil_atom(defs, cur) { return Ok(out); }\n\
                 let Sexpr::List(xs) = cur else { return Err(format!(\"expected list, got {cur:?}\")); };\n\
                 if xs.len() != 3 || !matches!(&xs[0], Sexpr::Atom(t) if t == \"cons\" || (t.len() >= 3 && t.starts_with('C') && t.ends_with('\\'') && t[1..t.len()-1].bytes().all(|b| b.is_ascii_digit()))) { return Err(format!(\"bad cons arity or tag {}\", xs.len())); }\n\
                 out.push(item_fn(&xs[1])?);\n\
                 cur = resolve(defs, &xs[2]);\n\
             }\n}\n\n\
         fn parse_agree_counts(src: &str) -> Result<(usize, usize), String> {\n\
             let toks = tokenize(src);\n\
             for i in 0..toks.len().saturating_sub(8) {\n\
                 if toks[i] == \"Lemma\" && toks[i + 1] == \"states_agree\" && toks[i + 2] == \":\" && toks[i + 3] == \"compare'\" && toks[i + 4] == \"cases'\" && toks[i + 5] == \"=\" && toks[i + 6] == \"Agree\" {\n\
                     let st = toks[i + 7].parse::<usize>().map_err(|_| \"bad Agree states\".to_owned())?;\n\
                     let sp = toks[i + 8].parse::<usize>().map_err(|_| \"bad Agree steps\".to_owned())?;\n\
                     return Ok((st, sp));\n\
                 }\n\
             }\n\
             Err(\"missing `Lemma states_agree : compare' cases' = Agree <states> <steps>.` in States file\".to_owned())\n}\n\n",
    );
}

fn emit_state_and_change_parsers(out: &mut String, crate_name: &str, schema: &ClusterSchema) {
    emit_state_and_truths_parsers(out, crate_name, schema);
    emit_changes_and_cases_parsers(out, schema);
}

fn emit_state_and_truths_parsers(out: &mut String, crate_name: &str, schema: &ClusterSchema) {
    let mut h_parse = Vec::new();
    let mut h_assign = Vec::new();
    for (k, hist) in schema.histories().iter().enumerate() {
        let rn = rust_ident(hist.name());
        h_parse.push(format!(
            "    let {rn} = parse_hist_{k}(defs, &xs[{}])?;",
            4 + k
        ));
        h_assign.push(format!("        {rn},"));
    }
    let st_arity = 4 + schema.histories().len();
    out.push_str(&format!(
        "fn parse_state(defs: &BTreeMap<String, Sexpr>, expr: &Sexpr) -> Result<ClusterState, String> {{\n\
             let Sexpr::List(xs) = resolve(defs, expr) else {{ return Err(\"expected state'\".to_owned()); }};\n\
             if xs.len() != {st_arity} || !matches!(&xs[0], Sexpr::Atom(t) if t == \"state'\") {{ return Err(\"bad state' arity or tag\".to_owned()); }}\n\
             let n0 = parse_node(defs, &xs[1])?;\n\
             let rest_nodes = parse_cons_list(defs, &xs[2], |e| parse_node(defs, e))?;\n\
             if rest_nodes.len() + 1 != NODE_COUNT {{ return Err(\"wrong node count in state'\".to_owned()); }}\n\
             let nodes: [{crate_name}::Node; NODE_COUNT] = std::array::from_fn(|i| if i == 0 {{ n0 }} else {{ rest_nodes[i - 1] }});\n\
             let raw_net = parse_cons_list(defs, &xs[3], |e| parse_msg(defs, e))?;\n\
             let mut net = Vec::with_capacity(raw_net.len());\n\
             for m in raw_net {{ if !explore::insert_msg(&mut net, m) {{ return Err(\"duplicate message in state' net\".to_owned()); }} }}\n{}\n\
             Ok(ClusterState {{ nodes, net, {} }})\n}}\n\n\
         fn parse_truths(defs: &BTreeMap<String, Sexpr>, expr: &Sexpr) -> Result<Vec<bool>, String> {{\n\
             let mut out = Vec::new();\n\
             let mut cur = resolve(defs, expr);\n\
             loop {{\n\
                 match cur {{\n\
                     Sexpr::Atom(a) if a == \"Told\" => return Ok(out),\n\
                     Sexpr::List(xs) if xs.len() == 3 && matches!(&xs[0], Sexpr::Atom(t) if t == \"Truth\") => {{\n\
                         out.push(parse_b(defs, &xs[1])?);\n\
                         cur = resolve(defs, &xs[2]);\n\
                     }}\n\
                     other @ (Sexpr::Atom(_) | Sexpr::List(_)) => return Err(format!(\"bad Truths: {{other:?}}\")),\n\
                 }}\n\
             }}\n}}\n\n",
        h_parse.join("\n"),
        h_assign.join("\n")
    ));
}

fn emit_changes_and_cases_parsers(out: &mut String, schema: &ClusterSchema) {
    let mut ch_parse = Vec::new();
    for (k, hist) in schema.histories().iter().enumerate() {
        let rn = rust_ident(hist.name());
        let hn = hist.name();
        ch_parse.push(format!(
            "        match resolve(defs, &xs[{}]) {{\n\
                 Sexpr::Atom(a) if a == \"Kept_{hn}'\" => {{}}\n\
                 Sexpr::List(hs) if hs.len() == 2 && matches!(&hs[0], Sexpr::Atom(t) if t == \"Now_{hn}'\") => {{\n\
                     nxt.{rn} = parse_hist_{k}(defs, &hs[1])?;\n\
                 }}\n\
                 other @ (Sexpr::Atom(_) | Sexpr::List(_)) => return Err(format!(\"bad delta for {hn}: {{other:?}}\")),\n\
             }}",
            4 + k
        ));
    }
    let ch_arity = 5 + schema.histories().len();
    out.push_str(&format!(
        "fn parse_changes(defs: &BTreeMap<String, Sexpr>, parent: &ClusterState, expr: &Sexpr) -> Result<Vec<ClusterState>, String> {{\n\
             let mut out = Vec::new();\n\
             let mut cur = resolve(defs, expr);\n\
             loop {{\n\
                 match cur {{\n\
                     Sexpr::Atom(a) if a == \"NoMore'\" => return Ok(out),\n\
                     Sexpr::List(xs) if xs.len() == {ch_arity} && matches!(&xs[0], Sexpr::Atom(t) if t == \"Change'\") => {{\n\
                         let p = usize::try_from(parse_z(defs, &xs[1])?).map_err(|_| \"bad proc\".to_owned())?;\n\
                         if p >= NODE_COUNT {{ return Err(\"proc out of range\".to_owned()); }}\n\
                         let mut nxt = parent.clone();\n\
                         nxt.nodes[p] = parse_node(defs, &xs[2])?;\n\
                         let sent = parse_cons_list(defs, &xs[3], |e| parse_msg(defs, e))?;\n\
                         let mut seen_sent = BTreeSet::new();\n\
                         for m in sent {{ if !seen_sent.insert(m) {{ return Err(\"duplicate message in Change' sent\".to_owned()); }} let _a = explore::insert_msg(&mut nxt.net, m); }}\n{}\n\
                         out.push(nxt);\n\
                         cur = resolve(defs, &xs[{}]);\n\
                     }}\n\
                     other @ (Sexpr::Atom(_) | Sexpr::List(_)) => return Err(format!(\"bad Change': {{other:?}}\")),\n\
                 }}\n\
             }}\n}}\n\n\
         fn parse_cases_list(defs: &BTreeMap<String, Sexpr>, expr: &Sexpr) -> Result<Vec<ParsedCase>, String> {{\n\
             let mut out = Vec::new();\n\
             let mut cur = resolve(defs, expr);\n\
             loop {{\n\
                 match cur {{\n\
                     Sexpr::Atom(a) if a == \"Done\" => return Ok(out),\n\
                     Sexpr::List(xs) if xs.len() == 5 && matches!(&xs[0], Sexpr::Atom(t) if t == \"Case\") => {{\n\
                         let st = parse_state(defs, &xs[1])?;\n\
                         let succs = parse_changes(defs, &st, &xs[2])?;\n\
                         let truths = parse_truths(defs, &xs[3])?;\n\
                         out.push((st, succs, truths));\n\
                         cur = resolve(defs, &xs[4]);\n\
                     }}\n\
                     other @ (Sexpr::Atom(_) | Sexpr::List(_)) => return Err(format!(\"bad Case: {{other:?}}\")),\n\
                 }}\n\
             }}\n}}\n\n",
        ch_parse.join("\n"),
        ch_arity - 1
    ));
}

fn emit_verify_all(out: &mut String, is_covering: bool) {
    emit_closure_and_meta_reader(out, is_covering);
    emit_verify_init_and_case(out, is_covering);
    emit_verify_file_and_all(out, is_covering);
}

fn emit_closure_and_meta_reader(out: &mut String, is_covering: bool) {
    let closure_fn = if is_covering {
        "fn check_covering_closure(ctx: &CheckCtx<'_>, succs: &[ClusterState]) -> Result<(), String> {\n\
             for s in succs {\n\
                 let sc = ctx.model.control(s);\n\
                 let covered = ctx.by_control.get(&sc).is_some_and(|ks| ks.iter().any(|k| ctx.model.covers(k, s)));\n\
                 if !covered { return Err(\"invariant 5 failed: successor is neither kept nor covered by a kept state\".to_owned()); }\n\
             }\n\
             Ok(())\n}\n\n"
    } else {
        "fn check_covering_closure(ctx: &CheckCtx<'_>, succs: &[ClusterState]) -> Result<(), String> {\n\
             for s in succs {\n\
                 if !ctx.kept_set.contains(s) { return Err(\"invariant 5 failed: successor is not a kept state\".to_owned()); }\n\
             }\n\
             Ok(())\n}\n\n"
    };
    out.push_str(
        "fn read_states_txt(dir: &Path) -> Result<(usize, usize, usize, usize), String> {\n\
             let text = fs::read_to_string(dir.join(\"states.txt\")).map_err(|e| format!(\"states.txt: {e}\"))?;\n\
             let (mut states, mut files, mut per_file, mut steps) = (None, None, None, None);\n\
             for line in text.lines() {\n\
                 if let Some(v) = line.strip_prefix(\"states \") { states = Some(v.parse::<usize>().map_err(|_| \"bad states\".to_owned())?); }\n\
                 else if let Some(v) = line.strip_prefix(\"files \") { files = Some(v.parse::<usize>().map_err(|_| \"bad files\".to_owned())?); }\n\
                 else if let Some(v) = line.strip_prefix(\"per_file \") { per_file = Some(v.parse::<usize>().map_err(|_| \"bad per_file\".to_owned())?); }\n\
                 else if let Some(v) = line.strip_prefix(\"steps \") { steps = Some(v.parse::<usize>().map_err(|_| \"bad steps\".to_owned())?); }\n\
             }\n\
             Ok((states.ok_or(\"missing states\")?, files.ok_or(\"missing files\")?, per_file.ok_or(\"missing per_file\")?, steps.ok_or(\"missing steps\")?))\n\
         }\n\n",
    );
    out.push_str(closure_fn);
}

fn emit_verify_init_and_case(out: &mut String, is_covering: bool) {
    let by_control_field = if is_covering {
        "    by_control: HashMap<ClusterControl, Vec<&'a ClusterState>>,\n"
    } else {
        ""
    };
    out.push_str(&format!(
        "struct CheckCtx<'a> {{\n\
             model: &'a ClusterModel,\n\
             kept_set: BTreeSet<&'a ClusterState>,\n\
         {by_control_field}\
             seen: BTreeSet<ClusterState>,\n\
         }}\n\n"
    ));
    out.push_str(
        "fn verify_init(model: &ClusterModel, dir: &Path) -> Result<(), String> {\n\
             let init = model.init_states().into_iter().next().ok_or_else(|| \"empty init_states\".to_owned())?;\n\
             let start_src = fs::read_to_string(dir.join(\"Start.v\")).map_err(|e| format!(\"Start.v: {e}\"))?;\n\
             let start_defs = parse_defs(&start_src)?;\n\
             let init_expr = start_defs.get(\"init'\").ok_or_else(|| \"missing init' in Start.v\".to_owned())?;\n\
             if parse_state(&start_defs, init_expr)? != init {\n\
                 return Err(\"invariant 1 failed: Start.v init' differs from cluster initial state\".to_owned());\n\
             }\n\
             Ok(())\n}\n\n\
         fn verify_case(\n\
             ctx: &mut CheckCtx<'_>,\n\
             fname: &str,\n\
             st: &ClusterState,\n\
             written_succs: &[ClusterState],\n\
             written_truths: &[bool],\n\
         ) -> Result<usize, String> {\n\
             if !ctx.kept_set.contains(st) { return Err(format!(\"invariant 2 failed: {fname} holds unseen state\")); }\n\
             if !ctx.seen.insert(st.clone()) { return Err(format!(\"invariant 2 failed: {fname} duplicates state\")); }\n\
             if written_truths != explore::eval_truths(st).as_slice() {\n\
                 return Err(format!(\"invariant 3 failed: {fname} wrong truth values\"));\n\
             }\n\
             let (steps, expected_pairs) = explore::dedup_successors(ctx.model, st);\n\
             let expected_succs: BTreeSet<ClusterState> = expected_pairs.into_iter().map(|(_, s)| s).collect();\n\
             let mut written_set: BTreeSet<ClusterState> = BTreeSet::new();\n\
             for ws in written_succs {\n\
                 if !written_set.insert(ws.clone()) { return Err(format!(\"invariant 4 failed: {fname} duplicate successor\")); }\n\
             }\n\
             if written_set != expected_succs { return Err(format!(\"invariant 4 failed: {fname} successor mismatch\")); }\n\
             let all_succ_vec: Vec<ClusterState> = expected_succs.into_iter().collect();\n\
             check_covering_closure(ctx, &all_succ_vec)?;\n\
             Ok(steps)\n}\n\n",
    );
}

fn emit_verify_file_and_all(out: &mut String, is_covering: bool) {
    let ctx_init = if is_covering {
        "    let mut by_control: HashMap<ClusterControl, Vec<&ClusterState>> = HashMap::with_capacity(kept.len());\n\
             for k in kept { by_control.entry(model.control(k)).or_default().push(k); }\n\
             let mut ctx = CheckCtx { model, kept_set: kept.iter().collect(), by_control, seen: BTreeSet::new() };\n"
    } else {
        "    let mut ctx = CheckCtx { model, kept_set: kept.iter().collect(), seen: BTreeSet::new() };\n"
    };
    out.push_str(&format!(
        "fn verify_states_file(\n\
             ctx: &mut CheckCtx<'_>,\n\
             dir: &Path,\n\
             fname: &str,\n\
             want_fs: usize,\n\
         ) -> Result<(usize, usize), String> {{\n\
             let src = fs::read_to_string(dir.join(fname)).map_err(|e| format!(\"{{fname}}: {{e}}\"))?;\n\
             let (lemma_states, lemma_steps) = parse_agree_counts(&src)?;\n\
             let defs = parse_defs(&src)?;\n\
             let cases_expr = defs.get(\"cases'\").ok_or_else(|| \"missing cases'\".to_owned())?;\n\
             let groups = parse_cons_list(&defs, cases_expr, |e| Ok(e.clone()))?;\n\
             let mut file_states = 0usize;\n\
             let mut file_steps = 0usize;\n\
             for g in &groups {{\n\
                 for (st, written_succs, written_truths) in parse_cases_list(&defs, g)? {{\n\
                     file_states += 1;\n\
                     file_steps += verify_case(ctx, fname, &st, &written_succs, &written_truths)?;\n\
                 }}\n\
             }}\n\
             if file_states != want_fs {{ return Err(format!(\"invariant 2 failed: {{fname}} has {{file_states}} states, expected {{want_fs}}\")); }}\n\
             if file_states != lemma_states || file_steps != lemma_steps {{ return Err(format!(\"invariant 6 failed: {{fname}} Agree counts mismatch\")); }}\n\
             Ok((file_states, file_steps))\n}}\n\n\
         pub(crate) fn verify_all(model: &ClusterModel, dir: &Path, kept: &[ClusterState], expected_per_file: usize) -> Result<(), String> {{\n\
             verify_init(model, dir)?;\n\
             let (txt_states, txt_files, txt_per_file, txt_steps) = read_states_txt(dir)?;\n\
             if txt_per_file != expected_per_file {{ return Err(\"invariant 6 failed: per_file differs\".to_owned()); }}\n\
             let expected_files = if kept.is_empty() {{ 0 }} else {{ kept.len().div_ceil(expected_per_file) }};\n\
             if txt_files != expected_files {{ return Err(\"invariant 6 failed: file count differs\".to_owned()); }}\n\
             for entry in fs::read_dir(dir).map_err(|e| format!(\"read dir: {{e}}\"))? {{\n\
                 let name = entry.map_err(|e| format!(\"dir entry: {{e}}\"))?.file_name().to_string_lossy().into_owned();\n\
                 if let Some(stem) = name.strip_prefix(\"States_\").and_then(|s| s.strip_suffix(\".v\")) {{\n\
                     let idx = stem.parse::<usize>().map_err(|_| format!(\"invalid States file `{{name}}`\"))?;\n\
                     if idx == 0 || idx > txt_files {{ return Err(format!(\"unexpected extra States file `{{name}}`\")); }}\n\
                 }}\n\
             }}\n\
         {ctx_init}\
             let (mut sum_states, mut sum_steps) = (0usize, 0usize);\n\
             for k in 1..=txt_files {{\n\
                 let fname = format!(\"States_{{k}}.v\");\n\
                 let want_fs = if k < txt_files {{ expected_per_file }} else {{ kept.len() - expected_per_file * (txt_files - 1) }};\n\
                 let (fs_n, sp_n) = verify_states_file(&mut ctx, dir, &fname, want_fs)?;\n\
                 sum_states += fs_n;\n\
                 sum_steps += sp_n;\n\
             }}\n\
             if ctx.seen.len() != ctx.kept_set.len() {{ return Err(\"invariant 2 failed: kept state missing from files\".to_owned()); }}\n\
             if sum_states != txt_states || sum_steps != txt_steps {{ return Err(\"invariant 6 failed: states.txt totals mismatch\".to_owned()); }}\n\
             Ok(())\n}}\n"
    ));
}
