// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::path::Path;
use std::process::Command;

use ultrastate_rust::{write_text_to_dir, SweepDep};

use super::explore_emit_tests::{compile_shared, emit_cluster_to_dir, repo_root, rocq_compile};

fn copy_dir_flat(src: &Path, dst: &Path) {
    std::fs::create_dir_all(dst).unwrap();
    for entry in std::fs::read_dir(src).unwrap().flatten() {
        if entry.path().is_file() {
            let _c = std::fs::copy(entry.path(), dst.join(entry.file_name())).unwrap();
        }
    }
}

fn run_read(bin: &Path, dir: &Path) -> std::process::Output {
    Command::new(bin)
        .args([dir.to_str().unwrap(), "read", "5"])
        .output()
        .unwrap()
}

fn assert_read_fails(bin: &Path, dir: &Path, expected_substr: &str, label: &str) {
    let out = run_read(bin, dir);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        !out.status.success(),
        "{label}: expected read failure, got success"
    );
    assert!(
        stderr.contains(expected_substr),
        "{label}: expected `{expected_substr}`, got `{stderr}`"
    );
}

struct TamperEnv {
    lib_dir: std::path::PathBuf,
    step_dir: std::path::PathBuf,
    cluster_dir: std::path::PathBuf,
    rocq_dir: std::path::PathBuf,
    work: std::path::PathBuf,
    bin: std::path::PathBuf,
    base_dir: std::path::PathBuf,
}

fn setup_tamper_env(root: &Path, work: &Path) -> TamperEnv {
    let target_dir = work.join("cargo-target");
    let sweep_dep = SweepDep::Path(
        root.join("crates/ultrastate_sweep")
            .to_str()
            .unwrap()
            .to_owned(),
    );
    let (lib_dir, step_dir, cluster_dir) = compile_shared(work);
    let rocq_dir = root.join("conformance/fixtures/rocq/counter/rocq");
    let core_txt =
        "crate counter_core\ncluster CounterCluster\nset full\ninstance mkConstants 2 2\n";
    let crate_dir = work.join("out/counter_core");
    let (_, text_v) = emit_cluster_to_dir(&rocq_dir, core_txt, &crate_dir, &sweep_dep);
    let build = Command::new("cargo")
        .args([
            "build",
            "--offline",
            "--manifest-path",
            crate_dir.join("Cargo.toml").to_str().unwrap(),
            "--target-dir",
            target_dir.to_str().unwrap(),
            "--features",
            "explore",
            "--bin",
            "check",
        ])
        .output()
        .unwrap();
    assert!(
        build.status.success(),
        "{}",
        String::from_utf8_lossy(&build.stderr)
    );
    let bin = target_dir.join("debug/check");
    let base_dir = work.join("base_states");
    let base_parent = work.join("base_parent");
    write_text_to_dir(&base_parent, &text_v).unwrap();
    std::fs::create_dir_all(&base_dir).unwrap();
    let _cp = std::fs::copy(base_parent.join("states/Text.v"), base_dir.join("Text.v")).unwrap();
    let st = Command::new(&bin)
        .args([base_dir.to_str().unwrap(), "states", "5"])
        .output()
        .unwrap();
    assert!(
        st.status.success(),
        "{}",
        String::from_utf8_lossy(&st.stderr)
    );
    assert!(run_read(&bin, &base_dir).status.success());
    TamperEnv {
        lib_dir,
        step_dir,
        cluster_dir,
        rocq_dir,
        work: work.to_path_buf(),
        bin,
        base_dir,
    }
}

fn check_inv1_and_inv2_shape(env: &TamperEnv, s1: &str) {
    // Invariant 1: tampered init' in Start.v
    let inv1 = env.work.join("inv1");
    copy_dir_flat(&env.base_dir, &inv1);
    let start = std::fs::read_to_string(inv1.join("Start.v")).unwrap();
    let bad_start = start.replacen("mkNode 0 0 (-1)", "mkNode 0 1 (-1)", 1);
    assert_ne!(start, bad_start);
    std::fs::write(inv1.join("Start.v"), bad_start).unwrap();
    assert_read_fails(&env.bin, &inv1, "invariant 1", "inv1");

    // Invariant 2a: missing state in States_1.v
    let inv2_miss = env.work.join("inv2_miss");
    copy_dir_flat(&env.base_dir, &inv2_miss);
    let c1_start = s1.find("Definition c1' : Cases' := (Case ").unwrap();
    let rest = &s1[c1_start..];
    let second_case = rest[33..].find("(Case ").unwrap() + 33;
    let patched = format!(
        "{}Definition c1' : Cases' := {}",
        &s1[..c1_start],
        &rest[second_case..]
    );
    std::fs::write(inv2_miss.join("States_1.v"), patched).unwrap();
    assert_read_fails(&env.bin, &inv2_miss, "invariant 2", "inv2_miss");

    // Invariant 2b: duplicate state in States_1.v
    let inv2_dup = env.work.join("inv2_dup");
    copy_dir_flat(&env.base_dir, &inv2_dup);
    let c1_prefix = "Definition c1' : Cases' := ";
    let c1_line = s1.lines().find(|l| l.starts_with(c1_prefix)).unwrap();
    let after_first = c1_prefix.len() + "(Case ".len();
    let first_case_end = c1_line[after_first..].find("(Case ").unwrap() + after_first;
    let first_case = &c1_line[c1_prefix.len()..first_case_end];
    let dup_line = format!(
        "{})",
        c1_line
            .trim_end_matches('.')
            .replacen(c1_prefix, &format!("{c1_prefix}{first_case}"), 1)
    );
    std::fs::write(
        inv2_dup.join("States_1.v"),
        s1.replace(c1_line, &format!("{dup_line}.")),
    )
    .unwrap();
    assert_read_fails(&env.bin, &inv2_dup, "invariant 2", "inv2_dup");
}

fn check_inv2_unseen(env: &TamperEnv, s1: &str, agree_line: &str, old_n: usize, old_steps: usize) {
    let inv2_unseen = env.work.join("inv2_unseen");
    copy_dir_flat(&env.base_dir, &inv2_unseen);
    let unseen_defs = "\
Definition u_n0' : Node := (mkNode 0 0 0).\n\
Definition u_n1' : Node := (mkNode 1 0 (-1)).\n\
Definition u_n0_t' : Node := (mkNode 0 1 0).\n\
Definition u_n1_t' : Node := (mkNode 1 1 (-1)).\n\
Definition u_w' : L2' := N2'.\n\
Definition u_h' : L3' := N3'.\n\
Definition u_ns' : L1' := (C1' u_n1' N1').\n\
Definition u_st' : State' := (state' u_n0' u_ns' u_w' u_h').\n\
Definition u_ch' : Changes' := (Change' 0 u_n0_t' u_w' Kept_full' (Change' 1 u_n1_t' u_w' Kept_full' NoMore')).\n\
Definition u_tr' : Truths := (Truth false (Truth true Told)).\n\
Definition cu' : Cases' := (Case u_st' u_ch' u_tr' Done).\n";
    let patched_unseen = s1
        .replace(
            "Definition cases' : list Cases' := ",
            &format!("{unseen_defs}Definition cases' : list Cases' := (cons cu' "),
        )
        .replace(
            agree_line,
            &format!(
                "Lemma states_agree : compare' cases' = Agree {} {}.",
                old_n + 1,
                old_steps + 2
            ),
        );
    let fixed_unseen =
        patched_unseen.replacen(".\n\nLemma states_agree", ").\n\nLemma states_agree", 1);
    std::fs::write(inv2_unseen.join("States_1.v"), fixed_unseen).unwrap();
    let proof_dir = env.work.join("unseen_proof");
    std::fs::create_dir_all(&proof_dir).unwrap();
    for (src, dst) in [
        (env.rocq_dir.join("out/Spec.v"), "Spec.v"),
        (env.rocq_dir.join("out/Exec.v"), "Exec.v"),
        (inv2_unseen.join("Text.v"), "Text.v"),
        (inv2_unseen.join("States_1.v"), "States_1.v"),
    ] {
        let _cp2 = std::fs::copy(src, proof_dir.join(dst)).unwrap();
    }
    for name in ["Spec.v", "Exec.v", "Text.v", "States_1.v"] {
        let _o = rocq_compile(
            &env.lib_dir,
            &env.step_dir,
            &env.cluster_dir,
            &proof_dir,
            &proof_dir.join(name),
        );
    }
    assert_read_fails(&env.bin, &inv2_unseen, "unseen state", "inv2_unseen");
}

fn check_inv3_inv4_inv6(
    env: &TamperEnv,
    s1: &str,
    agree_line: &str,
    old_n: usize,
    old_steps: usize,
) {
    // Invariant 3: flipped Truth
    let inv3 = env.work.join("inv3");
    copy_dir_flat(&env.base_dir, &inv3);
    let bad_t = s1.replacen("(Truth true ", "(Truth false ", 1);
    assert_ne!(s1, bad_t);
    std::fs::write(inv3.join("States_1.v"), bad_t).unwrap();
    assert_read_fails(&env.bin, &inv3, "invariant 3", "inv3");

    // Invariant 4a: missing successor
    let inv4_miss = env.work.join("inv4_miss");
    copy_dir_flat(&env.base_dir, &inv4_miss);
    let ch_pos = s1.find("(Change' ").unwrap();
    let mut depth = 0usize;
    let mut ch_end = ch_pos;
    for (off, ch) in s1[ch_pos..].char_indices() {
        if ch == '(' {
            depth += 1;
        } else if ch == ')' {
            depth -= 1;
            if depth == 0 {
                ch_end = ch_pos + off + 1;
                break;
            }
        }
    }
    let bad_4a = format!("{}NoMore'{}", &s1[..ch_pos], &s1[ch_end..]);
    std::fs::write(inv4_miss.join("States_1.v"), bad_4a).unwrap();
    assert_read_fails(&env.bin, &inv4_miss, "invariant 4", "inv4_miss");

    // Invariant 4b: extra successor (duplicate Change')
    let inv4_extra = env.work.join("inv4_extra");
    copy_dir_flat(&env.base_dir, &inv4_extra);
    let first_ch_end = s1[ch_pos..].find("Kept_full' ").unwrap() + ch_pos + "Kept_full' ".len();
    let first_ch_hdr = &s1[ch_pos..first_ch_end];
    let bad_4b = format!(
        "{}{first_ch_hdr}{}){}",
        &s1[..ch_pos],
        &s1[ch_pos..ch_end],
        &s1[ch_end..]
    );
    std::fs::write(inv4_extra.join("States_1.v"), bad_4b).unwrap();
    assert_read_fails(&env.bin, &inv4_extra, "invariant 4", "inv4_extra");

    // Invariant 6a: tampered Agree count
    let inv6_agree = env.work.join("inv6_agree");
    copy_dir_flat(&env.base_dir, &inv6_agree);
    let bad_agree = s1.replace(
        agree_line,
        &format!(
            "Lemma states_agree : compare' cases' = Agree {} {old_steps}.",
            old_n + 9
        ),
    );
    std::fs::write(inv6_agree.join("States_1.v"), bad_agree).unwrap();
    assert_read_fails(&env.bin, &inv6_agree, "invariant 6", "inv6_agree");

    // Invariant 6b: tampered states.txt steps
    let inv6_txt = env.work.join("inv6_txt");
    copy_dir_flat(&env.base_dir, &inv6_txt);
    let stxt = std::fs::read_to_string(inv6_txt.join("states.txt")).unwrap();
    let bad_stxt = stxt
        .lines()
        .map(|l| {
            if l.starts_with("steps ") {
                "steps 999999".to_owned()
            } else {
                l.to_owned()
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
        + "\n";
    std::fs::write(inv6_txt.join("states.txt"), bad_stxt).unwrap();
    assert_read_fails(&env.bin, &inv6_txt, "invariant 6", "inv6_txt");
}

#[test]
fn test_counter_read_refuses_all_six_invariants() {
    if !crate::utils_tests::has_rocq("test_counter_read_refuses_all_six_invariants") {
        return;
    }
    let root = repo_root();
    let work = root.join("target/tmp/ultrastate_rust_explore_tamper");
    let _rm = std::fs::remove_dir_all(&work);
    let env = setup_tamper_env(&root, &work);
    let s1 = std::fs::read_to_string(env.base_dir.join("States_1.v")).unwrap();
    let agree_line = s1
        .lines()
        .find(|l| l.starts_with("Lemma states_agree"))
        .unwrap();
    let toks: Vec<&str> = agree_line.split_whitespace().collect();
    let old_n: usize = toks[7].parse().unwrap();
    let old_steps: usize = toks[8].trim_end_matches('.').parse().unwrap();

    check_inv1_and_inv2_shape(&env, &s1);
    check_inv2_unseen(&env, &s1, agree_line, old_n, old_steps);
    check_inv3_inv4_inv6(&env, &s1, agree_line, old_n, old_steps);
}
