// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Case emitter binary (built-in `std` only): writes `Lib.v`, `Init.v`, and chunked
//! `Cases_<Arm>.v` files for Rocq to check as the oracle.

use std::fs;
use std::path::Path;

const CHUNK_SIZE: usize = 4096;

fn main() {
let args: Vec<String> = std::env::args().skip(1).collect();
let out_dir = args.first().map_or(".", String::as_str);
let dir = Path::new(out_dir);
if let Err(err) = fs::create_dir_all(dir) {
eprintln!("cannot create output dir: {err}");
std::process::exit(1);
}
write_file(&dir.join("Lib.v"), &emit_lib_v());
write_file(&dir.join("Init.v"), &emit_init_v());
    write_file(&dir.join("Cases_Tick.v"), &emit_cases_tick());
    write_file(&dir.join("Cases_Acquire.v"), &emit_cases_acquire());
    write_file(&dir.join("Cases_Release.v"), &emit_cases_release());
}

fn write_file(path: &Path, text: &str) {
if let Err(err) = fs::write(path, text) {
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
            checks.push(format!("Bool.eqb (andb {} {}) {}", gb(a), gb(b), gb(lease_core::andb(a, b))));
            checks.push(format!("Bool.eqb (orb {} {}) {}", gb(a), gb(b), gb(lease_core::orb(a, b))));
            checks.push(format!("Bool.eqb (Bool.eqb {} {}) {}", gb(a), gb(b), gb(lease_core::bool_eqb(a, b))));
        }
        checks.push(format!("Bool.eqb (negb {}) {}", gb(a), gb(lease_core::negb(a))));
    }
    let nums: [i64; 11] = [-9, -7, -6, -3, -1, 0, 1, 3, 6, 7, 9];
    for &a in &nums {
        for &b in &nums {
            checks.push(format!("({} + {} =? {})", gz(a), gz(b), gz(lease_core::z_add(a, b))));
            checks.push(format!("({} - {} =? {})", gz(a), gz(b), gz(lease_core::z_sub(a, b))));
            checks.push(format!("(Z.div {} {} =? {})", gz(a), gz(b), gz(lease_core::z_div(a, b))));
            checks.push(format!("(Z.modulo {} {} =? {})", gz(a), gz(b), gz(lease_core::z_mod(a, b))));
            checks.push(format!("Bool.eqb ({} =? {}) {}", gz(a), gz(b), gb(lease_core::z_eqb(a, b))));
            checks.push(format!("Bool.eqb ({} <=? {}) {}", gz(a), gz(b), gb(lease_core::z_leb(a, b))));
            checks.push(format!("Bool.eqb ({} <? {}) {}", gz(a), gz(b), gb(lease_core::z_ltb(a, b))));
        }
    }
    let edges: [(i64, i64); 9] = [
        (i64::MAX, 0), (i64::MIN, 0), (i64::MAX, 1), (i64::MIN, 1),
        (i64::MAX, -1), (i64::MIN, 2), (i64::MIN, -2), (i64::MAX - 1, -1), (i64::MIN, -1),
    ];
    for (a, b) in edges {
        checks.push(format!("(Z.modulo {} {} =? {})", gz(a), gz(b), gz(lease_core::z_mod(a, b))));
        if !(a == i64::MIN && b == -1) {
            checks.push(format!("(Z.div {} {} =? {})", gz(a), gz(b), gz(lease_core::z_div(a, b))));
        }
    }
    append_list_and_table_checks(&mut checks);
    out.push_str(&format!("Definition lib_checks : list bool := [\n  {}\n].\n\n", checks.join(";\n  ")));
    out.push_str("Definition lib_case_count : nat := length lib_checks.\n");
    out.push_str("Lemma lib_ok : forallb (fun b => b) lib_checks = true.\nProof. vm_compute. reflexivity. Qed.\n");
    out
}

fn append_list_and_table_checks(checks: &mut Vec<String>) {
    let (nil_buf, nil_len) = lease_core::list_nil::<i64, 4>(0);
    checks.push(format!("Bool.eqb (nilb (@nil Z)) {}", gb(lease_core::seq_nilb(&nil_buf[..nil_len]))));
    checks.push(format!("Bool.eqb (nilb [1]) {}", gb(lease_core::seq_nilb(&[1_i64]))));
    checks.push(format!("(len (@nil Z) =? {})", lease_core::seq_len(&nil_buf[..nil_len])));
    let (cons_buf, cons_len) = lease_core::list_cons::<i64, 4>(5, &[1, 2], 0);
    checks.push(format!("list_eqb Z.eqb (cons 5 [1; 2]) {}", glist_z(&cons_buf[..cons_len])));
    checks.push(format!("(len (cons 5 [1; 2]) =? {})", lease_core::seq_len(&cons_buf[..cons_len])));
    let (app_buf, app_len) = lease_core::list_app::<i64, 4>(&[1, 2], &[3], 0);
    checks.push(format!("list_eqb Z.eqb (app [1; 2] [3]) {}", glist_z(&app_buf[..app_len])));
    for idx in 0_i64..=4 {
        checks.push(format!("(elt 99 [1; 2; 3] {} =? {})", gz(idx), gz(lease_core::seq_elt(99, &app_buf[..app_len], idx))));
    }
    let (map_buf, map_len) = lease_core::list_map::<i64, i64, 4>(&[1, 2, 3], 0, |x| 10 - x);
    checks.push(format!("list_eqb Z.eqb (map (fun x => 10 - x) [1; 2; 3]) {}", glist_z(&map_buf[..map_len])));
    let (flt_buf, flt_len) = lease_core::list_filter::<i64, 4>(&[1, 2, 3, 4], 0, |x| x <= 2);
    checks.push(format!("list_eqb Z.eqb (filter (fun x => x <=? 2) [1; 2; 3; 4]) {}", glist_z(&flt_buf[..flt_len])));
    checks.push(format!("Bool.eqb (forallb (fun x => x <=? 3) [1; 2; 3]) {}", gb(lease_core::list_forallb(&[1_i64, 2, 3], |x| x <= 3))));
    checks.push(format!("Bool.eqb (existsb (fun x => x =? 2) [1; 2; 3]) {}", gb(lease_core::list_existsb(&[1_i64, 2, 3], |x| x == 2))));
    let (fm_buf, fm_len) = lease_core::list_flat_map::<i64, i64, 6>(&[1, 2], 0, |x| ([x, x + 10, 0, 0, 0, 0], 2));
    checks.push(format!("list_eqb Z.eqb (flat_map (fun x => [x; x + 10]) [1; 2]) {}", glist_z(&fm_buf[..fm_len])));
    let (zr_buf, zr_len) = lease_core::zr::<4>(2, 5);
    checks.push(format!("list_eqb Z.eqb (zr 2 5) {}", glist_z(&zr_buf[..zr_len])));
    let (mem_buf, mem_len) = lease_core::members::<4>(3);
    checks.push(format!("list_eqb Z.eqb (members 3) {}", glist_z(&mem_buf[..mem_len])));
    checks.push(format!("(choose (zr 2 5) (fun x => x =? 4) =? {})", gz(lease_core::choose(&zr_buf[..zr_len], |x| x == 4))));
    checks.push(format!("(choose (zr 2 5) (fun x => x =? 9) =? {})", gz(lease_core::choose(&zr_buf[..zr_len], |x| x == 9))));
    checks.push(format!("(card 3 (fun x => x =? 1) =? {})", gz(lease_core::card(3, |x| x == 1))));
    checks.push(format!("Bool.eqb (majb 3 (fun x => x <=? 1)) {}", gb(lease_core::majb(3, |x| x <= 1))));
    checks.push(format!("Bool.eqb (majb 3 (fun x => x =? 0)) {}", gb(lease_core::majb(3, |x| x == 0))));
    checks.push(format!("Bool.eqb (subsetb 3 (fun x => x =? 1) (fun x => x <=? 1)) {}", gb(lease_core::subsetb(3, |x| x == 1, |x| x <= 1))));
    let tab = lease_core::tabulate::<i64, 3>(1, 0, |x| x + 10);
    let upd_tab = lease_core::upd(tab, 1, 2, 99);
    checks.push(format!("list_eqb Z.eqb (tabulate 1 3 (fun x => x + 10)) {}", glist_z(&tab)));
    for key in 0_i64..=4 {
        checks.push(format!("(look 77 1 (tabulate 1 3 (fun x => x + 10)) {} =? {})", gz(key), gz(lease_core::look(77, 1, &tab, key))));
    }
    checks.push(format!("list_eqb Z.eqb (map (upd (fun x => x + 10) 2 99) (zr 1 3)) {}", glist_z(&upd_tab)));
}

const SPEC_INSTANCE: &str = "mkConstants 2 10 3 100";

fn fmt_grant(v: lease_core::Grant) -> String {
    format!("(mkGrant {} {})", gz(i64::from(v.client())), gz(i64::from(v.until())))
}

fn fmt_node(v: lease_core::Node) -> String {
    format!("(mkNode {} {} {})", gz(i64::from(v.now())), gz(i64::from(v.holder())), gz(i64::from(v.deadline())))
}

fn fmt_event(v: lease_core::Event) -> String {
    match v.case() {
        lease_core::EventCase::Tick { time } => format!("(Tick {})", gz(i64::from(time))),
        lease_core::EventCase::Acquire { client } => format!("(Acquire {})", gz(i64::from(client))),
        lease_core::EventCase::Release { client } => format!("(Release {})", gz(i64::from(client))),
    }
}

fn fmt_node_out(v: lease_core::NodeOut) -> String {
let xs = match v.out() { Some(x) => format!("[{}]", fmt_grant(x)), None => "[]".to_owned() };
format!("(mkOut {} {xs})", fmt_node(v.node()))
}

fn emit_init_v() -> String {
let mut entries: Vec<String> = Vec::new();
    entries.push(fmt_node(lease_core::init_node()));
    format!(
"From Stdlib Require Import ZArith List Bool.\n\
From Proof Require Import Spec Names.\n\
Import ListNotations.\n\
Open Scope Z_scope.\n\
Local Instance _inst : Constants := {SPEC_INSTANCE}.\n\n\
Definition init_cases : list Node := [\n  {}\n].\n\n\
Lemma init_ok : forallb (fun n => node_eqb InitNode n) init_cases = true.\n\
Proof. vm_compute. reflexivity. Qed.\n",
entries.join(";\n  ")
)
}

fn emit_cases_tick() -> String {
let mut cases: Vec<String> = Vec::new();
    for n_now in [0_i8, 1_i8, 2_i8, 3_i8, 4_i8, 5_i8, 6_i8, 7_i8, 8_i8, 9_i8, 10_i8, 11_i8, 12_i8, 13_i8, 14_i8, 15_i8, 16_i8, 17_i8, 18_i8, 19_i8, 20_i8, 21_i8, 22_i8, 23_i8, 24_i8, 25_i8, 26_i8, 27_i8, 28_i8, 29_i8, 30_i8, 31_i8, 32_i8, 33_i8, 34_i8, 35_i8, 36_i8, 37_i8, 38_i8, 39_i8, 40_i8, 41_i8, 42_i8, 43_i8, 44_i8, 45_i8, 46_i8, 47_i8, 48_i8, 49_i8, 50_i8, 51_i8, 52_i8, 53_i8, 54_i8, 55_i8, 56_i8, 57_i8, 58_i8, 59_i8, 60_i8, 61_i8, 62_i8, 63_i8, 64_i8, 65_i8, 66_i8, 67_i8, 68_i8, 69_i8, 70_i8, 71_i8, 72_i8, 73_i8, 74_i8, 75_i8, 76_i8, 77_i8, 78_i8, 79_i8, 80_i8, 81_i8, 82_i8, 83_i8, 84_i8, 85_i8, 86_i8, 87_i8, 88_i8, 89_i8, 90_i8, 91_i8, 92_i8, 93_i8, 94_i8, 95_i8, 96_i8, 97_i8, 98_i8, 99_i8, 100_i8] {
        for e_time in [0_i8, 1_i8, 2_i8, 3_i8, 4_i8, 5_i8, 6_i8, 7_i8, 8_i8, 9_i8, 10_i8, 11_i8, 12_i8, 13_i8, 14_i8, 15_i8, 16_i8, 17_i8, 18_i8, 19_i8, 20_i8, 21_i8, 22_i8, 23_i8, 24_i8, 25_i8, 26_i8, 27_i8, 28_i8, 29_i8, 30_i8, 31_i8, 32_i8, 33_i8, 34_i8, 35_i8, 36_i8, 37_i8, 38_i8, 39_i8, 40_i8, 41_i8, 42_i8, 43_i8, 44_i8, 45_i8, 46_i8, 47_i8, 48_i8, 49_i8, 50_i8, 51_i8, 52_i8, 53_i8, 54_i8, 55_i8, 56_i8, 57_i8, 58_i8, 59_i8, 60_i8, 61_i8, 62_i8, 63_i8, 64_i8, 65_i8, 66_i8, 67_i8, 68_i8, 69_i8, 70_i8, 71_i8, 72_i8, 73_i8, 74_i8, 75_i8, 76_i8, 77_i8, 78_i8, 79_i8, 80_i8, 81_i8, 82_i8, 83_i8, 84_i8, 85_i8, 86_i8, 87_i8, 88_i8, 89_i8, 90_i8, 91_i8, 92_i8, 93_i8, 94_i8, 95_i8, 96_i8, 97_i8, 98_i8, 99_i8, 100_i8] {
            for fill_idx in 0usize..2 {
                let n_holder = if fill_idx == 0 { -1_i8 } else { 1_i8 };
                let n_deadline = if fill_idx == 0 { 0_i8 } else { 110_i8 };
                let Some(node) = lease_core::Node::try_new(n_now, n_holder, n_deadline) else { continue; };
                let Some(ev) = lease_core::Event::tick(e_time) else { continue; };
                let res = lease_core::step(node, ev);
                cases.push(format!("(({}, {}), {})", fmt_node(node), fmt_event(ev), fmt_node_out(res)));
            }
        }
    }
    let mut v = format!(
"From Stdlib Require Import ZArith List Bool.\n\
From Proof Require Import Spec Names.\n\
Import ListNotations.\n\
Open Scope Z_scope.\n\
Local Instance _inst : Constants := {SPEC_INSTANCE}.\n\n"
);
let mut chunk_names: Vec<String> = Vec::new();
let mut lemma_names: Vec<String> = Vec::new();
for (idx, chunk) in cases.chunks(CHUNK_SIZE).enumerate() {
let name = format!("cases_Tick_{idx}");
let lemma = format!("check_Tick_{idx}");
v.push_str(&format!("Definition {name} : list ((Node * Event) * NodeOut) := [\n  {}\n].\n\n", chunk.join(";\n  ")));
v.push_str(&format!("Lemma {lemma} : forallb check_Tick {name} = true.\nProof. vm_compute. reflexivity. Qed.\n\n"));
chunk_names.push(name);
lemma_names.push(lemma);
}
v.push_str(&format!("Definition cases_Tick : list ((Node * Event) * NodeOut) := {}.\n", if chunk_names.is_empty() { "[]".to_owned() } else { chunk_names.join(" ++ ") }));
v.push_str("Definition cases_Tick_count : nat := length cases_Tick.\n");
if lemma_names.is_empty() {
v.push_str("Lemma check_Tick_all : forallb check_Tick cases_Tick = true.\nProof. reflexivity. Qed.\n");
} else {
let rw = lemma_names.join(", ");
v.push_str(&format!("Lemma check_Tick_all : forallb check_Tick cases_Tick = true.\nProof. unfold cases_Tick. repeat rewrite forallb_app. rewrite {rw}. reflexivity. Qed.\n"));
}
v
}

fn emit_cases_acquire() -> String {
let mut cases: Vec<String> = Vec::new();
    for n_now in [0_i8, 1_i8, 2_i8, 3_i8, 4_i8, 5_i8, 6_i8, 7_i8, 8_i8, 9_i8, 10_i8, 11_i8, 12_i8, 13_i8, 14_i8, 15_i8, 16_i8, 17_i8, 18_i8, 19_i8, 20_i8, 21_i8, 22_i8, 23_i8, 24_i8, 25_i8, 26_i8, 27_i8, 28_i8, 29_i8, 30_i8, 31_i8, 32_i8, 33_i8, 34_i8, 35_i8, 36_i8, 37_i8, 38_i8, 39_i8, 40_i8, 41_i8, 42_i8, 43_i8, 44_i8, 45_i8, 46_i8, 47_i8, 48_i8, 49_i8, 50_i8, 51_i8, 52_i8, 53_i8, 54_i8, 55_i8, 56_i8, 57_i8, 58_i8, 59_i8, 60_i8, 61_i8, 62_i8, 63_i8, 64_i8, 65_i8, 66_i8, 67_i8, 68_i8, 69_i8, 70_i8, 71_i8, 72_i8, 73_i8, 74_i8, 75_i8, 76_i8, 77_i8, 78_i8, 79_i8, 80_i8, 81_i8, 82_i8, 83_i8, 84_i8, 85_i8, 86_i8, 87_i8, 88_i8, 89_i8, 90_i8, 91_i8, 92_i8, 93_i8, 94_i8, 95_i8, 96_i8, 97_i8, 98_i8, 99_i8, 100_i8] {
        for n_holder in [-1_i8, 0_i8, 1_i8] {
            for n_deadline in [0_i8, 1_i8, 2_i8, 3_i8, 4_i8, 5_i8, 6_i8, 7_i8, 8_i8, 9_i8, 10_i8, 11_i8, 12_i8, 13_i8, 14_i8, 15_i8, 16_i8, 17_i8, 18_i8, 19_i8, 20_i8, 21_i8, 22_i8, 23_i8, 24_i8, 25_i8, 26_i8, 27_i8, 28_i8, 29_i8, 30_i8, 31_i8, 32_i8, 33_i8, 34_i8, 35_i8, 36_i8, 37_i8, 38_i8, 39_i8, 40_i8, 41_i8, 42_i8, 43_i8, 44_i8, 45_i8, 46_i8, 47_i8, 48_i8, 49_i8, 50_i8, 51_i8, 52_i8, 53_i8, 54_i8, 55_i8, 56_i8, 57_i8, 58_i8, 59_i8, 60_i8, 61_i8, 62_i8, 63_i8, 64_i8, 65_i8, 66_i8, 67_i8, 68_i8, 69_i8, 70_i8, 71_i8, 72_i8, 73_i8, 74_i8, 75_i8, 76_i8, 77_i8, 78_i8, 79_i8, 80_i8, 81_i8, 82_i8, 83_i8, 84_i8, 85_i8, 86_i8, 87_i8, 88_i8, 89_i8, 90_i8, 91_i8, 92_i8, 93_i8, 94_i8, 95_i8, 96_i8, 97_i8, 98_i8, 99_i8, 100_i8, 101_i8, 102_i8, 103_i8, 104_i8, 105_i8, 106_i8, 107_i8, 108_i8, 109_i8, 110_i8] {
                for e_client in [0_i8, 1_i8] {
                    for _fill_idx in 0usize..1 {
                        let Some(node) = lease_core::Node::try_new(n_now, n_holder, n_deadline) else { continue; };
                        let Some(ev) = lease_core::Event::acquire(e_client) else { continue; };
                        let res = lease_core::step(node, ev);
                        cases.push(format!("(({}, {}), {})", fmt_node(node), fmt_event(ev), fmt_node_out(res)));
                    }
                }
            }
        }
    }
    let mut v = format!(
"From Stdlib Require Import ZArith List Bool.\n\
From Proof Require Import Spec Names.\n\
Import ListNotations.\n\
Open Scope Z_scope.\n\
Local Instance _inst : Constants := {SPEC_INSTANCE}.\n\n"
);
let mut chunk_names: Vec<String> = Vec::new();
let mut lemma_names: Vec<String> = Vec::new();
for (idx, chunk) in cases.chunks(CHUNK_SIZE).enumerate() {
let name = format!("cases_Acquire_{idx}");
let lemma = format!("check_Acquire_{idx}");
v.push_str(&format!("Definition {name} : list ((Node * Event) * NodeOut) := [\n  {}\n].\n\n", chunk.join(";\n  ")));
v.push_str(&format!("Lemma {lemma} : forallb check_Acquire {name} = true.\nProof. vm_compute. reflexivity. Qed.\n\n"));
chunk_names.push(name);
lemma_names.push(lemma);
}
v.push_str(&format!("Definition cases_Acquire : list ((Node * Event) * NodeOut) := {}.\n", if chunk_names.is_empty() { "[]".to_owned() } else { chunk_names.join(" ++ ") }));
v.push_str("Definition cases_Acquire_count : nat := length cases_Acquire.\n");
if lemma_names.is_empty() {
v.push_str("Lemma check_Acquire_all : forallb check_Acquire cases_Acquire = true.\nProof. reflexivity. Qed.\n");
} else {
let rw = lemma_names.join(", ");
v.push_str(&format!("Lemma check_Acquire_all : forallb check_Acquire cases_Acquire = true.\nProof. unfold cases_Acquire. repeat rewrite forallb_app. rewrite {rw}. reflexivity. Qed.\n"));
}
v
}

fn emit_cases_release() -> String {
let mut cases: Vec<String> = Vec::new();
    for n_holder in [-1_i8, 0_i8, 1_i8] {
        for e_client in [0_i8, 1_i8] {
            if n_holder == 1_i8 && e_client == 1_i8 { continue; }
            for fill_idx in 0usize..2 {
                let n_now = if fill_idx == 0 { 0_i8 } else { 100_i8 };
                let n_deadline = if fill_idx == 0 { 0_i8 } else { 110_i8 };
                let Some(node) = lease_core::Node::try_new(n_now, n_holder, n_deadline) else { continue; };
                let Some(ev) = lease_core::Event::release(e_client) else { continue; };
                let res = lease_core::step(node, ev);
                cases.push(format!("(({}, {}), {})", fmt_node(node), fmt_event(ev), fmt_node_out(res)));
            }
        }
    }
    let mut v = format!(
"From Stdlib Require Import ZArith List Bool.\n\
From Proof Require Import Spec Names.\n\
Import ListNotations.\n\
Open Scope Z_scope.\n\
Local Instance _inst : Constants := {SPEC_INSTANCE}.\n\n"
);
let mut chunk_names: Vec<String> = Vec::new();
let mut lemma_names: Vec<String> = Vec::new();
for (idx, chunk) in cases.chunks(CHUNK_SIZE).enumerate() {
let name = format!("cases_Release_{idx}");
let lemma = format!("check_Release_{idx}");
v.push_str(&format!("Definition {name} : list ((Node * Event) * NodeOut) := [\n  {}\n].\n\n", chunk.join(";\n  ")));
v.push_str(&format!("Lemma {lemma} : forallb check_Release {name} = true.\nProof. vm_compute. reflexivity. Qed.\n\n"));
chunk_names.push(name);
lemma_names.push(lemma);
}
v.push_str(&format!("Definition cases_Release : list ((Node * Event) * NodeOut) := {}.\n", if chunk_names.is_empty() { "[]".to_owned() } else { chunk_names.join(" ++ ") }));
v.push_str("Definition cases_Release_count : nat := length cases_Release.\n");
if lemma_names.is_empty() {
v.push_str("Lemma check_Release_all : forallb check_Release cases_Release = true.\nProof. reflexivity. Qed.\n");
} else {
let rw = lemma_names.join(", ");
v.push_str(&format!("Lemma check_Release_all : forallb check_Release cases_Release = true.\nProof. unfold cases_Release. repeat rewrite forallb_app. rewrite {rw}. reflexivity. Qed.\n"));
}
v
}

