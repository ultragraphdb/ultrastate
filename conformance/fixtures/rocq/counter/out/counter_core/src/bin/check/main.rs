// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Cluster check binary: writes core `Cases_<Arm>.v` files by default, and under
//! `--features explore` runs full or covering state exploration (`states` / `read`).

#[cfg(feature = "explore")]
mod explore;
#[cfg(feature = "explore")]
mod states_emit;
#[cfg(feature = "explore")]
mod states_read;

fn main() {
let args: Vec<String> = std::env::args().skip(1).collect();
if args.len() >= 2 && (args[1] == "states" || args[1] == "read") {
run_explore_cmd(&args);
return;
}
let out_dir = args.first().map_or(".", String::as_str);
emit_all_core_cases(std::path::Path::new(out_dir));
}

#[cfg(feature = "explore")]
fn run_explore_cmd(args: &[String]) {
let per_file = match args.get(2) {
Some(raw) => match raw.parse::<usize>() {
Ok(n) if n > 0 => n,
Ok(_) | Err(_) => {
eprintln!("invalid per-file state count `{raw}` (expected positive integer)");
std::process::exit(2);
}
},
None => 5_000,
};
let dir = std::path::Path::new(&args[0]);
let res = if args[1] == "states" {
explore::run_states(dir, per_file)
} else {
explore::run_read(dir, per_file)
};
if let Err(err) = res {
eprintln!("{err}");
std::process::exit(1);
}
}

#[cfg(not(feature = "explore"))]
fn run_explore_cmd(_args: &[String]) {
eprintln!("rebuild with `--features explore` to run `states` or `read`");
std::process::exit(2);
}

const CHUNK_SIZE: usize = 4096;

pub(crate) fn emit_all_core_cases(dir: &std::path::Path) {
if let Err(err) = std::fs::create_dir_all(dir) {
eprintln!("cannot create output dir: {err}");
std::process::exit(1);
}
write_file(&dir.join("Lib.v"), &emit_lib_v());
write_file(&dir.join("Init.v"), &emit_init_v());
    emit_cases_tick(dir);
    emit_cases_tell(dir);
    emit_cases_ev_full(dir);
}

pub(crate) fn write_file(path: &std::path::Path, text: &str) {
if let Err(err) = std::fs::write(path, text) {
eprintln!("cannot write {}: {err}", path.display());
std::process::exit(1);
}
}

fn gz(n: i64) -> String {
    if n < 0 { format!("({n})") } else { n.to_string() }
}

fn gb(b: bool) -> &'static str {
    if b { "true" } else { "false" }
}

fn glist_z(xs: &[i64]) -> String {
    let parts: Vec<String> = xs.iter().map(|&x| gz(x)).collect();
    format!("[{}]", parts.join("; "))
}

fn emit_lib_v() -> String {
    let mut out = String::from(
        "From Stdlib Require Import ZArith List Bool.\nFrom UltraState Require Import Ranges Majority Update Sequences Tables Finite.\nImport ListNotations.\nOpen Scope Z_scope.\n\n"
    );
    let mut checks: Vec<String> = Vec::new();
    for a in [false, true] {
        for b in [false, true] {
            checks.push(format!("Bool.eqb (andb {} {}) {}", gb(a), gb(b), gb(counter_core::andb(a, b))));
            checks.push(format!("Bool.eqb (orb {} {}) {}", gb(a), gb(b), gb(counter_core::orb(a, b))));
            checks.push(format!("Bool.eqb (Bool.eqb {} {}) {}", gb(a), gb(b), gb(counter_core::bool_eqb(a, b))));
        }
        checks.push(format!("Bool.eqb (negb {}) {}", gb(a), gb(counter_core::negb(a))));
    }
    let nums: [i64; 11] = [-9, -7, -6, -3, -1, 0, 1, 3, 6, 7, 9];
    for &a in &nums {
        for &b in &nums {
            checks.push(format!("({} + {} =? {})", gz(a), gz(b), gz(counter_core::z_add(a, b))));
            checks.push(format!("({} - {} =? {})", gz(a), gz(b), gz(counter_core::z_sub(a, b))));
            checks.push(format!("(Z.div {} {} =? {})", gz(a), gz(b), gz(counter_core::z_div(a, b))));
            checks.push(format!("(Z.modulo {} {} =? {})", gz(a), gz(b), gz(counter_core::z_mod(a, b))));
            checks.push(format!("Bool.eqb ({} =? {}) {}", gz(a), gz(b), gb(counter_core::z_eqb(a, b))));
            checks.push(format!("Bool.eqb ({} <=? {}) {}", gz(a), gz(b), gb(counter_core::z_leb(a, b))));
            checks.push(format!("Bool.eqb ({} <? {}) {}", gz(a), gz(b), gb(counter_core::z_ltb(a, b))));
        }
    }
    let edges: [(i64, i64); 9] = [
        (i64::MAX, 0), (i64::MIN, 0), (i64::MAX, 1), (i64::MIN, 1),
        (i64::MAX, -1), (i64::MIN, 2), (i64::MIN, -2), (i64::MAX - 1, -1), (i64::MIN, -1),
    ];
    for (a, b) in edges {
        checks.push(format!("(Z.modulo {} {} =? {})", gz(a), gz(b), gz(counter_core::z_mod(a, b))));
        if !(a == i64::MIN && b == -1) {
            checks.push(format!("(Z.div {} {} =? {})", gz(a), gz(b), gz(counter_core::z_div(a, b))));
        }
    }
    append_list_and_table_checks(&mut checks);
    out.push_str(&format!("Definition lib_checks : list bool := [\n  {}\n].\n\n", checks.join(";\n  ")));
    out.push_str("Definition lib_case_count : nat := length lib_checks.\n");
    out.push_str("Lemma lib_ok : forallb (fun b => b) lib_checks = true.\nProof. vm_compute. reflexivity. Qed.\n");
    out
}

fn append_list_and_table_checks(checks: &mut Vec<String>) {
    let (nil_buf, nil_len) = counter_core::list_nil::<i64, 4>(0);
    checks.push(format!("Bool.eqb (nilb (@nil Z)) {}", gb(counter_core::seq_nilb(&nil_buf[..nil_len]))));
    checks.push(format!("Bool.eqb (nilb [1]) {}", gb(counter_core::seq_nilb(&[1_i64]))));
    checks.push(format!("(len (@nil Z) =? {})", counter_core::seq_len(&nil_buf[..nil_len])));
    let (cons_buf, cons_len) = counter_core::list_cons::<i64, 4>(5, &[1, 2], 0);
    checks.push(format!("list_eqb Z.eqb (cons 5 [1; 2]) {}", glist_z(&cons_buf[..cons_len])));
    checks.push(format!("(len (cons 5 [1; 2]) =? {})", counter_core::seq_len(&cons_buf[..cons_len])));
    let (app_buf, app_len) = counter_core::list_app::<i64, 4>(&[1, 2], &[3], 0);
    checks.push(format!("list_eqb Z.eqb (app [1; 2] [3]) {}", glist_z(&app_buf[..app_len])));
    for idx in 0_i64..=4 {
        checks.push(format!("(elt 99 [1; 2; 3] {} =? {})", gz(idx), gz(counter_core::seq_elt(99, &app_buf[..app_len], idx))));
    }
    let (map_buf, map_len) = counter_core::list_map::<i64, i64, 4>(&[1, 2, 3], 0, |x| 10 - x);
    checks.push(format!("list_eqb Z.eqb (map (fun x => 10 - x) [1; 2; 3]) {}", glist_z(&map_buf[..map_len])));
    let (flt_buf, flt_len) = counter_core::list_filter::<i64, 4>(&[1, 2, 3, 4], 0, |x| x <= 2);
    checks.push(format!("list_eqb Z.eqb (filter (fun x => x <=? 2) [1; 2; 3; 4]) {}", glist_z(&flt_buf[..flt_len])));
    checks.push(format!("Bool.eqb (forallb (fun x => x <=? 3) [1; 2; 3]) {}", gb(counter_core::list_forallb(&[1_i64, 2, 3], |x| x <= 3))));
    checks.push(format!("Bool.eqb (existsb (fun x => x =? 2) [1; 2; 3]) {}", gb(counter_core::list_existsb(&[1_i64, 2, 3], |x| x == 2))));
    let (fm_buf, fm_len) = counter_core::list_flat_map::<i64, i64, 6>(&[1, 2], 0, |x| ([x, x + 10, 0, 0, 0, 0], 2));
    checks.push(format!("list_eqb Z.eqb (flat_map (fun x => [x; x + 10]) [1; 2]) {}", glist_z(&fm_buf[..fm_len])));
    let (zr_buf, zr_len) = counter_core::zr::<4>(2, 5);
    checks.push(format!("list_eqb Z.eqb (zr 2 5) {}", glist_z(&zr_buf[..zr_len])));
    let (mem_buf, mem_len) = counter_core::members::<4>(3);
    checks.push(format!("list_eqb Z.eqb (members 3) {}", glist_z(&mem_buf[..mem_len])));
    checks.push(format!("(choose (zr 2 5) (fun x => x =? 4) =? {})", gz(counter_core::choose(&zr_buf[..zr_len], |x| x == 4))));
    checks.push(format!("(choose (zr 2 5) (fun x => x =? 9) =? {})", gz(counter_core::choose(&zr_buf[..zr_len], |x| x == 9))));
    checks.push(format!("(card 3 (fun x => x =? 1) =? {})", gz(counter_core::card(3, |x| x == 1))));
    checks.push(format!("Bool.eqb (majb 3 (fun x => x <=? 1)) {}", gb(counter_core::majb(3, |x| x <= 1))));
    checks.push(format!("Bool.eqb (majb 3 (fun x => x =? 0)) {}", gb(counter_core::majb(3, |x| x == 0))));
    checks.push(format!("Bool.eqb (subsetb 3 (fun x => x =? 1) (fun x => x <=? 1)) {}", gb(counter_core::subsetb(3, |x| x == 1, |x| x <= 1))));
    let tab = counter_core::tabulate::<i64, 3>(1, 0, |x| x + 10);
    let upd_tab = counter_core::upd(tab, 1, 2, 99);
    checks.push(format!("list_eqb Z.eqb (tabulate 1 3 (fun x => x + 10)) {}", glist_z(&tab)));
    for key in 0_i64..=4 {
        checks.push(format!("(look 77 1 (tabulate 1 3 (fun x => x + 10)) {} =? {})", gz(key), gz(counter_core::look(77, 1, &tab, key))));
    }
    checks.push(format!("list_eqb Z.eqb (map (upd (fun x => x + 10) 2 99) (zr 1 3)) {}", glist_z(&upd_tab)));
}

type InternedPlainRows = (Vec<(String, String)>, Vec<(String, String)>, Vec<String>);

fn intern_term(table: &mut std::collections::HashMap<String, usize>, defs: &mut Vec<(String, String)>, prefix: &str, ty: &str, expr: String) -> String {
if let Some(id) = table.get(&expr) {
return format!("{prefix}{id}");
}
let id = defs.len();
let name = format!("{prefix}{id}");
defs.push((format!("{name} : {ty}"), expr.clone()));
let _prev = table.insert(expr, id);
name
}

fn intern_plain_rows(cases: &[(String, String, String)]) -> InternedPlainRows {
let mut ntab = std::collections::HashMap::new();
let mut otab = std::collections::HashMap::new();
let mut ndefs = Vec::new();
let mut odefs = Vec::new();
let mut rows = Vec::with_capacity(cases.len());
for (ns, es, os) in cases {
let nr = intern_term(&mut ntab, &mut ndefs, "n", "Node", ns.clone());
let or = intern_term(&mut otab, &mut odefs, "o", "NodeOut", os.clone());
rows.push(format!("(({nr}, {es}), {or})"));
}
(ndefs, odefs, rows)
}

fn write_plain_cases_arm(out_dir: &std::path::Path, arm: &str, cases: &[(String, String, String)]) {
if cases.len() <= CHUNK_SIZE {
let (ndefs, odefs, rows) = intern_plain_rows(cases);
let mut v = format!(
"From Stdlib Require Import ZArith List Bool.\n\
From Proof Require Import Spec Names.\n\
Import ListNotations.\n\
Open Scope Z_scope.\n\
Local Instance _inst : Constants := {SPEC_INSTANCE}.\n\n"
);
for (sig, expr) in ndefs.into_iter().chain(odefs) {
v.push_str(&format!("Local Definition {sig} := {expr}.\n"));
}
v.push_str(&format!("Definition cases_{arm} : list ((Node * Event) * NodeOut) := [\n  {}\n].\n\n", rows.join(";\n  ")));
v.push_str(&format!("Definition cases_{arm}_count : nat := length cases_{arm}.\n"));
v.push_str(&format!("Lemma check_{arm}_all : forallb check_{arm} cases_{arm} = true.\nProof. vm_compute. reflexivity. Qed.\n"));
write_file(&out_dir.join(format!("Cases_{arm}.v")), &v);
return;
}
let mut imports = Vec::new();
let mut shard_lists = Vec::new();
let mut shard_checks = Vec::new();
for (idx, chunk) in cases.chunks(CHUNK_SIZE).enumerate() {
let k = idx + 1;
let mod_name = format!("Cases_{arm}_{k}");
let (ndefs, odefs, rows) = intern_plain_rows(chunk);
let mut sv = format!(
"From Stdlib Require Import ZArith List Bool.\n\
From Proof Require Import Spec Names.\n\
Import ListNotations.\n\
Open Scope Z_scope.\n\
Local Instance _inst : Constants := {SPEC_INSTANCE}.\n\n"
);
for (sig, expr) in ndefs.into_iter().chain(odefs) {
sv.push_str(&format!("Local Definition {sig} := {expr}.\n"));
}
sv.push_str(&format!("Definition cases_{arm}_{k} : list ((Node * Event) * NodeOut) := [\n  {}\n].\n\n", rows.join(";\n  ")));
sv.push_str(&format!("Lemma check_{arm}_{k} : forallb check_{arm} cases_{arm}_{k} = true.\nProof. vm_compute. reflexivity. Qed.\n"));
write_file(&out_dir.join(format!("{mod_name}.v")), &sv);
imports.push(mod_name.clone());
shard_lists.push(format!("{mod_name}.cases_{arm}_{k}"));
shard_checks.push(format!("{mod_name}.check_{arm}_{k}"));
}
let v = format!(
"From Stdlib Require Import ZArith List Bool.\n\
From Proof Require Import Spec Names.\n\
From Proof Require Import {}.\n\
Import ListNotations.\n\
Open Scope Z_scope.\n\
Local Instance _inst : Constants := {SPEC_INSTANCE}.\n\n\
Definition cases_{arm} : list ((Node * Event) * NodeOut) :=\n  {}.\n\
Definition cases_{arm}_count : nat := length cases_{arm}.\n\
Lemma check_{arm}_all : forallb check_{arm} cases_{arm} = true.\n\
Proof. unfold cases_{arm}. repeat rewrite forallb_app. rewrite {}. reflexivity. Qed.\n",
imports.join(" "),
shard_lists.join(" ++ "),
shard_checks.join(", ")
);
write_file(&out_dir.join(format!("Cases_{arm}.v")), &v);
}

const SPEC_INSTANCE: &str = "mkConstants 2 2";

fn fmt_node(v: counter_core::Node) -> String {
    format!("(mkNode {} {} {})", gz(i64::from(v.me())), gz(i64::from(v.count())), gz(i64::from(v.heard())))
}

fn fmt_message(v: counter_core::Message) -> String {
    match v.case() {
        counter_core::MessageCase::Full { to, from } => format!("(Full {} {})", gz(i64::from(to)), gz(i64::from(from))),
    }
}

fn fmt_event(v: counter_core::Event) -> String {
    match v.case() {
        counter_core::EventCase::Tick => "Tick".to_owned(),
        counter_core::EventCase::Tell { server } => format!("(Tell {})", gz(i64::from(server))),
        counter_core::EventCase::EvFull { to, from } => format!("(EvFull {} {})", gz(i64::from(to)), gz(i64::from(from))),
    }
}

fn fmt_node_out(v: counter_core::NodeOut) -> String {
let xs = match v.out() { Some(x) => format!("[{}]", fmt_message(x)), None => "[]".to_owned() };
format!("(mkOut {} {xs})", fmt_node(v.node()))
}

fn emit_init_v() -> String {
let mut entries: Vec<String> = Vec::new();
    for p in [0_i8, 1_i8] {
let n = counter_core::init_node(p);
entries.push(format!("({}, {})", gz(i64::from(p)), fmt_node(n)));
}
    format!(
"From Stdlib Require Import ZArith List Bool.\n\
From Proof Require Import Spec Names.\n\
Import ListNotations.\n\
Open Scope Z_scope.\n\
Local Instance _inst : Constants := {SPEC_INSTANCE}.\n\n\
Definition init_cases : list (Z * Node) := [\n  {}\n].\n\n\
Lemma init_ok : forallb (fun '(p, n) => node_eqb (InitNode p) n) init_cases = true.\n\
Proof. vm_compute. reflexivity. Qed.\n",
entries.join(";\n  ")
)
}

fn emit_cases_tick(out_dir: &std::path::Path) {
let mut cases: Vec<(String, String, String)> = Vec::new();
    for n_count in [0_i8, 1_i8, 2_i8] {
        for fill_idx in 0usize..2 {
            let n_me = if fill_idx == 0 { 0_i8 } else { 1_i8 };
            let n_heard = if fill_idx == 0 { -1_i8 } else { 1_i8 };
            let Some(node) = counter_core::Node::try_new(n_me, n_count, n_heard) else { continue; };
            let ev = counter_core::Event::tick();
            let res = counter_core::step(node, ev);
            cases.push((fmt_node(node), fmt_event(ev), fmt_node_out(res)));
        }
    }
    write_plain_cases_arm(out_dir, "Tick", &cases);
}

fn emit_cases_tell(out_dir: &std::path::Path) {
let mut cases: Vec<(String, String, String)> = Vec::new();
    for n_me in [0_i8, 1_i8] {
        for n_count in [0_i8, 1_i8, 2_i8] {
            for e_server in [0_i8, 1_i8] {
                for fill_idx in 0usize..2 {
                    let n_heard = if fill_idx == 0 { -1_i8 } else { 1_i8 };
                    let Some(node) = counter_core::Node::try_new(n_me, n_count, n_heard) else { continue; };
                    let Some(ev) = counter_core::Event::tell(e_server) else { continue; };
                    let res = counter_core::step(node, ev);
                    cases.push((fmt_node(node), fmt_event(ev), fmt_node_out(res)));
                }
            }
        }
    }
    write_plain_cases_arm(out_dir, "Tell", &cases);
}

fn emit_cases_ev_full(out_dir: &std::path::Path) {
let mut cases: Vec<(String, String, String)> = Vec::new();
    for n_heard in [-1_i8, 0_i8, 1_i8] {
        for e_to in [0_i8, 1_i8] {
            for e_from in [0_i8, 1_i8] {
                for fill_idx in 0usize..2 {
                    let n_me = if fill_idx == 0 { 0_i8 } else { 1_i8 };
                    let n_count = if fill_idx == 0 { 0_i8 } else { 2_i8 };
                    let Some(node) = counter_core::Node::try_new(n_me, n_count, n_heard) else { continue; };
                    let Some(ev) = counter_core::Event::ev_full(e_to, e_from) else { continue; };
                    let res = counter_core::step(node, ev);
                    cases.push((fmt_node(node), fmt_event(ev), fmt_node_out(res)));
                }
            }
        }
    }
    write_plain_cases_arm(out_dir, "EvFull", &cases);
}

