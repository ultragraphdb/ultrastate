// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Generates `emit_lib_v()` in `check.rs` covering all 31 named Rocq functions across regular
//! and edge cases (all 4 floored-div sign quadrants, zero divisors, `i64` edges, `Set`, `choose`,
//! `elt`, `look`), comparing Rust outputs element-by-element against Rocq.

const LIB_CASES_HEAD: &str = "\
fn gz(n: i64) -> String {
    if n < 0 { format!(\"({n})\") } else { n.to_string() }
}

fn gb(b: bool) -> &'static str {
    if b { \"true\" } else { \"false\" }
}

fn glist_z(xs: &[i64]) -> String {
    let parts: Vec<String> = xs.iter().map(|&x| gz(x)).collect();
    format!(\"[{}]\", parts.join(\"; \"))
}

fn emit_lib_v() -> String {
    let mut out = String::from(
        \"From Stdlib Require Import ZArith List Bool.\\n\
         From UltraState Require Import Ranges Majority Update Sequences Tables Finite.\\n\
         Import ListNotations.\\n\
         Open Scope Z_scope.\\n\\n\"
    );
    let mut checks: Vec<String> = Vec::new();
    for a in [false, true] {
        for b in [false, true] {
            checks.push(format!(\"Bool.eqb (andb {} {}) {}\", gb(a), gb(b), gb({CRATE}::andb(a, b))));
            checks.push(format!(\"Bool.eqb (orb {} {}) {}\", gb(a), gb(b), gb({CRATE}::orb(a, b))));
            checks.push(format!(\"Bool.eqb (Bool.eqb {} {}) {}\", gb(a), gb(b), gb({CRATE}::bool_eqb(a, b))));
        }
        checks.push(format!(\"Bool.eqb (negb {}) {}\", gb(a), gb({CRATE}::negb(a))));
    }
    let nums: [i64; 11] = [-9, -7, -6, -3, -1, 0, 1, 3, 6, 7, 9];
    for &a in &nums {
        for &b in &nums {
            checks.push(format!(\"({} + {} =? {})\", gz(a), gz(b), gz({CRATE}::z_add(a, b))));
            checks.push(format!(\"({} - {} =? {})\", gz(a), gz(b), gz({CRATE}::z_sub(a, b))));
            checks.push(format!(\"(Z.div {} {} =? {})\", gz(a), gz(b), gz({CRATE}::z_div(a, b))));
            checks.push(format!(\"(Z.modulo {} {} =? {})\", gz(a), gz(b), gz({CRATE}::z_mod(a, b))));
            checks.push(format!(\"Bool.eqb ({} =? {}) {}\", gz(a), gz(b), gb({CRATE}::z_eqb(a, b))));
            checks.push(format!(\"Bool.eqb ({} <=? {}) {}\", gz(a), gz(b), gb({CRATE}::z_leb(a, b))));
            checks.push(format!(\"Bool.eqb ({} <? {}) {}\", gz(a), gz(b), gb({CRATE}::z_ltb(a, b))));
        }
    }
    let edges: [(i64, i64); 9] = [
        (i64::MAX, 0), (i64::MIN, 0), (i64::MAX, 1), (i64::MIN, 1),
        (i64::MAX, -1), (i64::MIN, 2), (i64::MIN, -2), (i64::MAX - 1, -1), (i64::MIN, -1),
    ];
    for (a, b) in edges {
        checks.push(format!(\"(Z.modulo {} {} =? {})\", gz(a), gz(b), gz({CRATE}::z_mod(a, b))));
        if !(a == i64::MIN && b == -1) {
            checks.push(format!(\"(Z.div {} {} =? {})\", gz(a), gz(b), gz({CRATE}::z_div(a, b))));
        }
    }
    append_list_and_table_checks(&mut checks);
    out.push_str(&format!(\"Definition lib_checks : list bool := [\\n  {}\\n].\\n\\n\", checks.join(\";\\n  \")));
    out.push_str(\"Definition lib_case_count : nat := length lib_checks.\\n\");
    out.push_str(\"Lemma lib_ok : forallb (fun b => b) lib_checks = true.\\nProof. vm_compute. reflexivity. Qed.\\n\");
    out
}

fn append_list_and_table_checks(checks: &mut Vec<String>) {
    let (nil_buf, nil_len) = {CRATE}::list_nil::<i64, 4>(0);
    checks.push(format!(\"Bool.eqb (nilb (@nil Z)) {}\", gb({CRATE}::seq_nilb(&nil_buf[..nil_len]))));
    checks.push(format!(\"Bool.eqb (nilb [1]) {}\", gb({CRATE}::seq_nilb(&[1_i64]))));
    checks.push(format!(\"(len (@nil Z) =? {})\", {CRATE}::seq_len(&nil_buf[..nil_len])));
    let (cons_buf, cons_len) = {CRATE}::list_cons::<i64, 4>(5, &[1, 2], 0);
    checks.push(format!(\"list_eqb Z.eqb (cons 5 [1; 2]) {}\", glist_z(&cons_buf[..cons_len])));
    checks.push(format!(\"(len (cons 5 [1; 2]) =? {})\", {CRATE}::seq_len(&cons_buf[..cons_len])));
    let (app_buf, app_len) = {CRATE}::list_app::<i64, 4>(&[1, 2], &[3], 0);
    checks.push(format!(\"list_eqb Z.eqb (app [1; 2] [3]) {}\", glist_z(&app_buf[..app_len])));
    for idx in 0_i64..=4 {
        checks.push(format!(\"(elt 99 [1; 2; 3] {} =? {})\", gz(idx), gz({CRATE}::seq_elt(99, &app_buf[..app_len], idx))));
    }
    let (map_buf, map_len) = {CRATE}::list_map::<i64, i64, 4>(&[1, 2, 3], 0, |x| 10 - x);
    checks.push(format!(\"list_eqb Z.eqb (map (fun x => 10 - x) [1; 2; 3]) {}\", glist_z(&map_buf[..map_len])));
    let (flt_buf, flt_len) = {CRATE}::list_filter::<i64, 4>(&[1, 2, 3, 4], 0, |x| x <= 2);
    checks.push(format!(\"list_eqb Z.eqb (filter (fun x => x <=? 2) [1; 2; 3; 4]) {}\", glist_z(&flt_buf[..flt_len])));
    checks.push(format!(\"Bool.eqb (forallb (fun x => x <=? 3) [1; 2; 3]) {}\", gb({CRATE}::list_forallb(&[1_i64, 2, 3], |x| x <= 3))));
    checks.push(format!(\"Bool.eqb (existsb (fun x => x =? 2) [1; 2; 3]) {}\", gb({CRATE}::list_existsb(&[1_i64, 2, 3], |x| x == 2))));
    let (fm_buf, fm_len) = {CRATE}::list_flat_map::<i64, i64, 6>(&[1, 2], 0, |x| ([x, x + 10, 0, 0, 0, 0], 2));
    checks.push(format!(\"list_eqb Z.eqb (flat_map (fun x => [x; x + 10]) [1; 2]) {}\", glist_z(&fm_buf[..fm_len])));
    let (zr_buf, zr_len) = {CRATE}::zr::<4>(2, 5);
    checks.push(format!(\"list_eqb Z.eqb (zr 2 5) {}\", glist_z(&zr_buf[..zr_len])));
    let (mem_buf, mem_len) = {CRATE}::members::<4>(3);
    checks.push(format!(\"list_eqb Z.eqb (members 3) {}\", glist_z(&mem_buf[..mem_len])));
    checks.push(format!(\"(choose (zr 2 5) (fun x => x =? 4) =? {})\", gz({CRATE}::choose(&zr_buf[..zr_len], |x| x == 4))));
    checks.push(format!(\"(choose (zr 2 5) (fun x => x =? 9) =? {})\", gz({CRATE}::choose(&zr_buf[..zr_len], |x| x == 9))));
    checks.push(format!(\"(card 3 (fun x => x =? 1) =? {})\", gz({CRATE}::card(3, |x| x == 1))));
    checks.push(format!(\"Bool.eqb (majb 3 (fun x => x <=? 1)) {}\", gb({CRATE}::majb(3, |x| x <= 1))));
    checks.push(format!(\"Bool.eqb (majb 3 (fun x => x =? 0)) {}\", gb({CRATE}::majb(3, |x| x == 0))));
    checks.push(format!(\"Bool.eqb (subsetb 3 (fun x => x =? 1) (fun x => x <=? 1)) {}\", gb({CRATE}::subsetb(3, |x| x == 1, |x| x <= 1))));
    let tab = {CRATE}::tabulate::<i64, 3>(1, 0, |x| x + 10);
    let upd_tab = {CRATE}::upd(tab, 1, 2, 99);
    checks.push(format!(\"list_eqb Z.eqb (tabulate 1 3 (fun x => x + 10)) {}\", glist_z(&tab)));
    for key in 0_i64..=4 {
        checks.push(format!(\"(look 77 1 (tabulate 1 3 (fun x => x + 10)) {} =? {})\", gz(key), gz({CRATE}::look(77, 1, &tab, key))));
    }
    checks.push(format!(\"list_eqb Z.eqb (map (upd (fun x => x + 10) 2 99) (zr 1 3)) {}\", glist_z(&upd_tab)));
";

const SET_CHECKS_TMPL: &str = "\
    let empty_s = {CRATE}::Set::EMPTY;
    let one_s = empty_s.with(0, 3, 1);
    let two_s = {CRATE}::Set::from_pred(0, 2, |x| x == 1 || x == 2);
    checks.push(format!(\"Bool.eqb true {}\", gb({CRATE}::Set::try_new(8, 3).is_none())));
    checks.push(format!(\"Bool.eqb true {}\", gb(two_s.contains(0, 3, 2) && !two_s.contains(0, 3, 0))));
    checks.push(format!(\"(card 3 (fun x => x =? 99) =? {})\", gz(empty_s.count())));
    checks.push(format!(\"(card 3 (fun x => x =? 1) =? {})\", gz(one_s.count())));
    checks.push(format!(\"Bool.eqb (majb 3 (fun x => (x =? 1) || (x =? 2))) {}\", gb(two_s.is_majority(3))));
    checks.push(format!(\"Bool.eqb (subsetb 3 (fun x => x =? 1) (fun x => (x =? 1) || (x =? 2))) {}\", gb(one_s.is_subset_of(two_s))));
    checks.push(format!(\"Bool.eqb (subsetb 3 (fun x => (x =? 1) || (x =? 2)) (fun x => x =? 1)) {}\", gb(two_s.is_subset_of(one_s))));
";

pub(super) fn append_lib_cases(out: &mut String, crate_name: &str, has_set: bool) {
    out.push_str(&LIB_CASES_HEAD.replace("{CRATE}", crate_name));
    if has_set {
        out.push_str(&SET_CHECKS_TMPL.replace("{CRATE}", crate_name));
    }
    out.push_str("}\n\n");
}
