// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Parses `Start.v`, `States_<k>.v`, and `states.txt` back through checked core
//! constructors and enforces all 6 read-back invariants.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fs;
use std::path::Path;
use ultrastate_sweep::{Covering, Model};

use crate::explore::{self, ClusterControl, ClusterModel, ClusterState, NODE_COUNT};

#[derive(Clone, Debug)]
enum Sexpr {
Atom(String),
List(Vec<Sexpr>),
}

type ParsedCase = (ClusterState, Vec<ClusterState>, Vec<bool>);

fn tokenize(src: &str) -> Vec<String> {
let mut out = Vec::new();
let bytes = src.as_bytes();
let mut i = 0usize;
while i < bytes.len() {
if bytes[i] == b'(' && i + 1 < bytes.len() && bytes[i + 1] == b'*' {
i += 2;
let mut depth = 1usize;
while i + 1 < bytes.len() && depth > 0 {
if bytes[i] == b'(' && bytes[i + 1] == b'*' { depth += 1; i += 2; }
else if bytes[i] == b'*' && bytes[i + 1] == b')' { depth -= 1; i += 2; }
else { i += 1; }
}
continue;
}
let b = bytes[i];
if b.is_ascii_whitespace() { i += 1; continue; }
if b == b'(' || b == b')' || b == b'.' { out.push(String::from(char::from(b))); i += 1; continue; }
let start = i;
while i < bytes.len() && !bytes[i].is_ascii_whitespace() && bytes[i] != b'(' && bytes[i] != b')' && bytes[i] != b'.' { i += 1; }
out.push(src[start..i].to_owned());
}
out
}

fn parse_sexpr(toks: &[String], pos: &mut usize) -> Result<Sexpr, String> {
let tok = toks.get(*pos).ok_or_else(|| "unexpected EOF".to_owned())?;
*pos += 1;
if tok != "(" { return Ok(Sexpr::Atom(tok.clone())); }
let mut items = Vec::new();
while toks.get(*pos).map(String::as_str) != Some(")") {
if *pos >= toks.len() { return Err("unclosed `(`".to_owned()); }
items.push(parse_sexpr(toks, pos)?);
}
*pos += 1;
Ok(Sexpr::List(items))
}

fn parse_defs(src: &str) -> Result<BTreeMap<String, Sexpr>, String> {
let toks = tokenize(src);
let mut defs = BTreeMap::new();
let mut i = 0usize;
while i < toks.len() {
if toks[i] == "Definition" {
let name = toks.get(i + 1).ok_or_else(|| "missing def name".to_owned())?.clone();
i += 2;
while i < toks.len() && toks[i] != ":=" { i += 1; }
i += 1;
let expr = parse_sexpr(&toks, &mut i)?;
if defs.insert(name.clone(), expr).is_some() {
return Err(format!("duplicate Definition `{name}`"));
}
}
i += 1;
}
Ok(defs)
}

fn resolve<'a>(defs: &'a BTreeMap<String, Sexpr>, expr: &'a Sexpr) -> &'a Sexpr {
let mut cur = expr;
let mut steps = 0usize;
while let Sexpr::Atom(a) = cur {
if steps > defs.len() { break; }
match defs.get(a) { Some(next) => { cur = next; steps += 1; }, None => break }
}
cur
}

fn parse_z(defs: &BTreeMap<String, Sexpr>, expr: &Sexpr) -> Result<i64, String> {
match resolve(defs, expr) {
Sexpr::Atom(a) => a.parse::<i64>().map_err(|_| format!("bad int `{a}`")),
Sexpr::List(xs) if xs.len() == 1 => parse_z(defs, &xs[0]),
other @ Sexpr::List(_) => Err(format!("expected int, got {other:?}")),
}
}

fn parse_b(defs: &BTreeMap<String, Sexpr>, expr: &Sexpr) -> Result<bool, String> {
match resolve(defs, expr) {
Sexpr::Atom(a) if a == "true" => Ok(true),
Sexpr::Atom(a) if a == "false" => Ok(false),
other @ (Sexpr::Atom(_) | Sexpr::List(_)) => Err(format!("expected bool, got {other:?}")),
}
}

fn is_nil_atom(defs: &BTreeMap<String, Sexpr>, expr: &Sexpr) -> bool {
matches!(resolve(defs, expr), Sexpr::Atom(a) if a == "nil" || (a.starts_with('N') && a.ends_with('\'')))
}

fn parse_cons_list<T, F>(defs: &BTreeMap<String, Sexpr>, expr: &Sexpr, mut item_fn: F) -> Result<Vec<T>, String>
where F: FnMut(&Sexpr) -> Result<T, String> {
let mut out = Vec::new();
let mut cur = resolve(defs, expr);
loop {
if is_nil_atom(defs, cur) { return Ok(out); }
let Sexpr::List(xs) = cur else { return Err(format!("expected list, got {cur:?}")); };
if xs.len() != 3 || !matches!(&xs[0], Sexpr::Atom(t) if t == "cons" || (t.len() >= 3 && t.starts_with('C') && t.ends_with('\'') && t[1..t.len()-1].bytes().all(|b| b.is_ascii_digit()))) { return Err(format!("bad cons arity or tag {}", xs.len())); }
out.push(item_fn(&xs[1])?);
cur = resolve(defs, &xs[2]);
}
}

fn parse_agree_counts(src: &str) -> Result<(usize, usize), String> {
let toks = tokenize(src);
for i in 0..toks.len().saturating_sub(8) {
if toks[i] == "Lemma" && toks[i + 1] == "states_agree" && toks[i + 2] == ":" && toks[i + 3] == "compare'" && toks[i + 4] == "cases'" && toks[i + 5] == "=" && toks[i + 6] == "Agree" {
let st = toks[i + 7].parse::<usize>().map_err(|_| "bad Agree states".to_owned())?;
let sp = toks[i + 8].parse::<usize>().map_err(|_| "bad Agree steps".to_owned())?;
return Ok((st, sp));
}
}
Err("missing `Lemma states_agree : compare' cases' = Agree <states> <steps>.` in States file".to_owned())
}

fn parse_node(defs: &BTreeMap<String, Sexpr>, expr: &Sexpr) -> Result<counter_core::Node, String> {
let Sexpr::List(xs) = resolve(defs, expr) else { return Err("expected Node".to_owned()); };
if xs.len() != 4 { return Err("bad Node arity".to_owned()); }
    let me = i8::try_from(parse_z(defs, &xs[1])?).map_err(|_| "int out of range".to_owned())?;
    let count = i8::try_from(parse_z(defs, &xs[2])?).map_err(|_| "int out of range".to_owned())?;
    let heard = i8::try_from(parse_z(defs, &xs[3])?).map_err(|_| "int out of range".to_owned())?;
counter_core::Node::try_new(me, count, heard).ok_or_else(|| "Node domain check failed".to_owned())
}

fn parse_msg(defs: &BTreeMap<String, Sexpr>, expr: &Sexpr) -> Result<counter_core::Message, String> {
    match resolve(defs, expr) {
        Sexpr::List(xs) if xs.len() == 3 && matches!(&xs[0], Sexpr::Atom(t) if t == "Full") => counter_core::Message::full(i8::try_from(parse_z(defs, &xs[1])?).map_err(|_| "int out of range".to_owned())?, i8::try_from(parse_z(defs, &xs[2])?).map_err(|_| "int out of range".to_owned())?).ok_or_else(|| "Message Full domain check failed".to_owned()),
        other @ (Sexpr::Atom(_) | Sexpr::List(_)) => Err(format!("bad Message: {other:?}")),
    }
}

fn parse_hist_0(defs: &BTreeMap<String, Sexpr>, e0: &Sexpr) -> Result<Vec<i64>, String> {
    { let mut v = parse_cons_list(defs, e0, |it0| parse_z(defs, it0))?; v.sort(); v.dedup(); Ok(v) }
}

fn parse_state(defs: &BTreeMap<String, Sexpr>, expr: &Sexpr) -> Result<ClusterState, String> {
let Sexpr::List(xs) = resolve(defs, expr) else { return Err("expected state'".to_owned()); };
if xs.len() != 5 || !matches!(&xs[0], Sexpr::Atom(t) if t == "state'") { return Err("bad state' arity or tag".to_owned()); }
let n0 = parse_node(defs, &xs[1])?;
let rest_nodes = parse_cons_list(defs, &xs[2], |e| parse_node(defs, e))?;
if rest_nodes.len() + 1 != NODE_COUNT { return Err("wrong node count in state'".to_owned()); }
let nodes: [counter_core::Node; NODE_COUNT] = std::array::from_fn(|i| if i == 0 { n0 } else { rest_nodes[i - 1] });
let raw_net = parse_cons_list(defs, &xs[3], |e| parse_msg(defs, e))?;
let mut net = Vec::with_capacity(raw_net.len());
for m in raw_net { if !explore::insert_msg(&mut net, m) { return Err("duplicate message in state' net".to_owned()); } }
    let full = parse_hist_0(defs, &xs[4])?;
Ok(ClusterState { nodes, net,         full, })
}

fn parse_truths(defs: &BTreeMap<String, Sexpr>, expr: &Sexpr) -> Result<Vec<bool>, String> {
let mut out = Vec::new();
let mut cur = resolve(defs, expr);
loop {
match cur {
Sexpr::Atom(a) if a == "Told" => return Ok(out),
Sexpr::List(xs) if xs.len() == 3 && matches!(&xs[0], Sexpr::Atom(t) if t == "Truth") => {
out.push(parse_b(defs, &xs[1])?);
cur = resolve(defs, &xs[2]);
}
other @ (Sexpr::Atom(_) | Sexpr::List(_)) => return Err(format!("bad Truths: {other:?}")),
}
}
}

fn parse_changes(defs: &BTreeMap<String, Sexpr>, parent: &ClusterState, expr: &Sexpr) -> Result<Vec<ClusterState>, String> {
let mut out = Vec::new();
let mut cur = resolve(defs, expr);
loop {
match cur {
Sexpr::Atom(a) if a == "NoMore'" => return Ok(out),
Sexpr::List(xs) if xs.len() == 6 && matches!(&xs[0], Sexpr::Atom(t) if t == "Change'") => {
let p = usize::try_from(parse_z(defs, &xs[1])?).map_err(|_| "bad proc".to_owned())?;
if p >= NODE_COUNT { return Err("proc out of range".to_owned()); }
let mut nxt = parent.clone();
nxt.nodes[p] = parse_node(defs, &xs[2])?;
let sent = parse_cons_list(defs, &xs[3], |e| parse_msg(defs, e))?;
let mut seen_sent = BTreeSet::new();
for m in sent { if !seen_sent.insert(m) { return Err("duplicate message in Change' sent".to_owned()); } let _a = explore::insert_msg(&mut nxt.net, m); }
        match resolve(defs, &xs[4]) {
Sexpr::Atom(a) if a == "Kept_full'" => {}
Sexpr::List(hs) if hs.len() == 2 && matches!(&hs[0], Sexpr::Atom(t) if t == "Now_full'") => {
nxt.full = parse_hist_0(defs, &hs[1])?;
}
other @ (Sexpr::Atom(_) | Sexpr::List(_)) => return Err(format!("bad delta for full: {other:?}")),
}
out.push(nxt);
cur = resolve(defs, &xs[5]);
}
other @ (Sexpr::Atom(_) | Sexpr::List(_)) => return Err(format!("bad Change': {other:?}")),
}
}
}

fn parse_cases_list(defs: &BTreeMap<String, Sexpr>, expr: &Sexpr) -> Result<Vec<ParsedCase>, String> {
let mut out = Vec::new();
let mut cur = resolve(defs, expr);
loop {
match cur {
Sexpr::Atom(a) if a == "Done" => return Ok(out),
Sexpr::List(xs) if xs.len() == 5 && matches!(&xs[0], Sexpr::Atom(t) if t == "Case") => {
let st = parse_state(defs, &xs[1])?;
let succs = parse_changes(defs, &st, &xs[2])?;
let truths = parse_truths(defs, &xs[3])?;
out.push((st, succs, truths));
cur = resolve(defs, &xs[4]);
}
other @ (Sexpr::Atom(_) | Sexpr::List(_)) => return Err(format!("bad Case: {other:?}")),
}
}
}

fn read_states_txt(dir: &Path) -> Result<(usize, usize, usize, usize), String> {
let text = fs::read_to_string(dir.join("states.txt")).map_err(|e| format!("states.txt: {e}"))?;
let (mut states, mut files, mut per_file, mut steps) = (None, None, None, None);
for line in text.lines() {
if let Some(v) = line.strip_prefix("states ") { states = Some(v.parse::<usize>().map_err(|_| "bad states".to_owned())?); }
else if let Some(v) = line.strip_prefix("files ") { files = Some(v.parse::<usize>().map_err(|_| "bad files".to_owned())?); }
else if let Some(v) = line.strip_prefix("per_file ") { per_file = Some(v.parse::<usize>().map_err(|_| "bad per_file".to_owned())?); }
else if let Some(v) = line.strip_prefix("steps ") { steps = Some(v.parse::<usize>().map_err(|_| "bad steps".to_owned())?); }
}
Ok((states.ok_or("missing states")?, files.ok_or("missing files")?, per_file.ok_or("missing per_file")?, steps.ok_or("missing steps")?))
}

fn check_covering_closure(ctx: &CheckCtx<'_>, succs: &[ClusterState]) -> Result<(), String> {
for s in succs {
let sc = ctx.model.control(s);
let covered = ctx.by_control.get(&sc).is_some_and(|ks| ks.iter().any(|k| ctx.model.covers(k, s)));
if !covered { return Err("invariant 5 failed: successor is neither kept nor covered by a kept state".to_owned()); }
}
Ok(())
}

struct CheckCtx<'a> {
model: &'a ClusterModel,
kept_set: BTreeSet<&'a ClusterState>,
    by_control: HashMap<ClusterControl, Vec<&'a ClusterState>>,
seen: BTreeSet<ClusterState>,
}

fn verify_init(model: &ClusterModel, dir: &Path) -> Result<(), String> {
let init = model.init_states().into_iter().next().ok_or_else(|| "empty init_states".to_owned())?;
let start_src = fs::read_to_string(dir.join("Start.v")).map_err(|e| format!("Start.v: {e}"))?;
let start_defs = parse_defs(&start_src)?;
let init_expr = start_defs.get("init'").ok_or_else(|| "missing init' in Start.v".to_owned())?;
if parse_state(&start_defs, init_expr)? != init {
return Err("invariant 1 failed: Start.v init' differs from cluster initial state".to_owned());
}
Ok(())
}

fn verify_case(
ctx: &mut CheckCtx<'_>,
fname: &str,
st: &ClusterState,
written_succs: &[ClusterState],
written_truths: &[bool],
) -> Result<usize, String> {
if !ctx.kept_set.contains(st) { return Err(format!("invariant 2 failed: {fname} holds unseen state")); }
if !ctx.seen.insert(st.clone()) { return Err(format!("invariant 2 failed: {fname} duplicates state")); }
if written_truths != explore::eval_truths(st).as_slice() {
return Err(format!("invariant 3 failed: {fname} wrong truth values"));
}
let (steps, expected_pairs) = explore::dedup_successors(ctx.model, st);
let expected_succs: BTreeSet<ClusterState> = expected_pairs.into_iter().map(|(_, s)| s).collect();
let mut written_set: BTreeSet<ClusterState> = BTreeSet::new();
for ws in written_succs {
if !written_set.insert(ws.clone()) { return Err(format!("invariant 4 failed: {fname} duplicate successor")); }
}
if written_set != expected_succs { return Err(format!("invariant 4 failed: {fname} successor mismatch")); }
let all_succ_vec: Vec<ClusterState> = expected_succs.into_iter().collect();
check_covering_closure(ctx, &all_succ_vec)?;
Ok(steps)
}

fn verify_states_file(
ctx: &mut CheckCtx<'_>,
dir: &Path,
fname: &str,
want_fs: usize,
) -> Result<(usize, usize), String> {
let src = fs::read_to_string(dir.join(fname)).map_err(|e| format!("{fname}: {e}"))?;
let (lemma_states, lemma_steps) = parse_agree_counts(&src)?;
let defs = parse_defs(&src)?;
let cases_expr = defs.get("cases'").ok_or_else(|| "missing cases'".to_owned())?;
let groups = parse_cons_list(&defs, cases_expr, |e| Ok(e.clone()))?;
let mut file_states = 0usize;
let mut file_steps = 0usize;
for g in &groups {
for (st, written_succs, written_truths) in parse_cases_list(&defs, g)? {
file_states += 1;
file_steps += verify_case(ctx, fname, &st, &written_succs, &written_truths)?;
}
}
if file_states != want_fs { return Err(format!("invariant 2 failed: {fname} has {file_states} states, expected {want_fs}")); }
if file_states != lemma_states || file_steps != lemma_steps { return Err(format!("invariant 6 failed: {fname} Agree counts mismatch")); }
Ok((file_states, file_steps))
}

pub(crate) fn verify_all(model: &ClusterModel, dir: &Path, kept: &[ClusterState], expected_per_file: usize) -> Result<(), String> {
verify_init(model, dir)?;
let (txt_states, txt_files, txt_per_file, txt_steps) = read_states_txt(dir)?;
if txt_per_file != expected_per_file { return Err("invariant 6 failed: per_file differs".to_owned()); }
let expected_files = if kept.is_empty() { 0 } else { kept.len().div_ceil(expected_per_file) };
if txt_files != expected_files { return Err("invariant 6 failed: file count differs".to_owned()); }
for entry in fs::read_dir(dir).map_err(|e| format!("read dir: {e}"))? {
let name = entry.map_err(|e| format!("dir entry: {e}"))?.file_name().to_string_lossy().into_owned();
if let Some(stem) = name.strip_prefix("States_").and_then(|s| s.strip_suffix(".v")) {
let idx = stem.parse::<usize>().map_err(|_| format!("invalid States file `{name}`"))?;
if idx == 0 || idx > txt_files { return Err(format!("unexpected extra States file `{name}`")); }
}
}
    let mut by_control: HashMap<ClusterControl, Vec<&ClusterState>> = HashMap::with_capacity(kept.len());
for k in kept { by_control.entry(model.control(k)).or_default().push(k); }
let mut ctx = CheckCtx { model, kept_set: kept.iter().collect(), by_control, seen: BTreeSet::new() };
let (mut sum_states, mut sum_steps) = (0usize, 0usize);
for k in 1..=txt_files {
let fname = format!("States_{k}.v");
let want_fs = if k < txt_files { expected_per_file } else { kept.len() - expected_per_file * (txt_files - 1) };
let (fs_n, sp_n) = verify_states_file(&mut ctx, dir, &fname, want_fs)?;
sum_states += fs_n;
sum_steps += sp_n;
}
if ctx.seen.len() != ctx.kept_set.len() { return Err("invariant 2 failed: kept state missing from files".to_owned()); }
if sum_states != txt_states || sum_steps != txt_steps { return Err("invariant 6 failed: states.txt totals mismatch".to_owned()); }
Ok(())
}
