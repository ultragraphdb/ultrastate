// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Self-tests for `ClusterGate` (`--covering`, `--states`, and `--cluster --self-test`).

mod case;
mod cluster_cases;

pub use case::{ClusterCase, ClusterCaseKind, CLUSTER_CASES};

use std::collections::BTreeMap;
use std::io::Write;
use std::path::{Path, PathBuf};

use case::{BASES, COVERING_BASES, STATES_BASE};

use super::{emit, ClusterGate};
use crate::utils::hash::{files_below, posix_relative};
use crate::utils::pins::{refused, ROCQ_VERSION};
use crate::utils::text_files::read_text;
use crate::{ClusterReceipt, CoreReceipt, ReceiptError, RocqProof, CLUSTER};

pub(super) const CLUSTER_FIXTURES: &str = "conformance/fixtures/cluster";

pub(super) fn run_covering_self_test(
    gate: &ClusterGate,
    out: &mut impl Write,
) -> Result<u8, ReceiptError> {
    gate.check_list()?;
    let mut failures = unlike(&gate.root)?;
    let own = gate.build.join("cluster-self-test");
    for base in COVERING_BASES {
        if !gate.root.join(CLUSTER_FIXTURES).join(base).is_dir() {
            continue;
        }
        run_clean_fixture(gate, &own, base, true, out, &mut failures)?;
    }
    for case in CLUSTER_CASES
        .iter()
        .filter(|c| c.kind() == ClusterCaseKind::Covering)
    {
        run_planted_fixture(gate, &own, case, true, out, &mut failures)?;
    }
    report_failures(out, &failures)
}

pub(super) fn run_states_self_test(
    gate: &ClusterGate,
    out: &mut impl Write,
) -> Result<u8, ReceiptError> {
    gate.check_list()?;
    let mut failures = unlike(&gate.root)?;
    let own = gate.build.join("cluster-self-test");
    if gate.root.join(CLUSTER_FIXTURES).join(STATES_BASE).is_dir() {
        run_clean_fixture(gate, &own, STATES_BASE, false, out, &mut failures)?;
    }
    for case in CLUSTER_CASES
        .iter()
        .filter(|c| c.kind() == ClusterCaseKind::States)
    {
        run_planted_fixture(gate, &own, case, false, out, &mut failures)?;
    }
    report_failures(out, &failures)
}

pub(super) fn run_cluster_self_test(
    gate: &ClusterGate,
    out: &mut impl Write,
) -> Result<u8, ReceiptError> {
    gate.check_list()?;
    let mut failures = unlike(&gate.root)?;
    cluster_cases::run_cluster_suite(gate, out, &mut failures)?;
    report_failures(out, &failures)
}

fn run_clean_fixture(
    gate: &ClusterGate,
    own: &Path,
    base: &str,
    covering: bool,
    out: &mut impl Write,
    failures: &mut Vec<String>,
) -> Result<(), ReceiptError> {
    let staged = stage_fixture_root(&gate.root, own, base, base, None)?;
    let sub = case_gate(gate, own, &staged, None, None);
    let mut text = Vec::new();
    let proved = if covering {
        sub.verify_covering(&staged.join("fixture"), &mut text)?
    } else {
        sub.verify_states(&staged.join("fixture"), &mut text)?
    };
    if proved.is_proved() {
        emit(out, &format!("self-test: proved: {base}\n"))?;
    } else {
        let log = String::from_utf8_lossy(&text);
        failures.push(format!(
            "{base}, which holds no error, was not proved:\n{log}"
        ));
    }
    Ok(())
}

fn run_planted_fixture(
    gate: &ClusterGate,
    own: &Path,
    case: &ClusterCase,
    covering: bool,
    out: &mut impl Write,
    failures: &mut Vec<String>,
) -> Result<(), ReceiptError> {
    if !gate.root.join(CLUSTER_FIXTURES).join(case.base()).is_dir()
        || !gate.root.join(CLUSTER_FIXTURES).join(case.name()).is_dir()
    {
        return Ok(());
    }
    let staged = stage_fixture_root(&gate.root, own, case.name(), case.base(), Some(case.name()))?;
    let only = (case.claim() != "states").then(|| case.claim());
    let sub = case_gate(gate, own, &staged, only, case.own_caps());
    let mut text = Vec::new();
    let ended = match if covering {
        sub.verify_covering(&staged.join("fixture"), &mut text)
    } else {
        sub.verify_states(&staged.join("fixture"), &mut text)
    } {
        Ok(proved) => proved
            .outcomes()
            .get(case.claim())
            .map(|o| (o.label(), o.to_string())),
        Err(error) => Some(("cannot run", error.to_string())),
    };
    check_case_outcome(case, ended, &text, out, failures)
}

pub(super) fn check_case_outcome(
    case: &ClusterCase,
    ended: Option<(&'static str, String)>,
    raw_log: &[u8],
    out: &mut impl Write,
    failures: &mut Vec<String>,
) -> Result<(), ReceiptError> {
    let text = String::from_utf8_lossy(raw_log).into_owned();
    let shows = |line: &str| line.contains(case.reason());
    match ended {
        Some((label, line))
            if label == case.expected() && (text.lines().any(shows) || shows(&line)) =>
        {
            emit(
                out,
                &format!("self-test: refused: {}: {line}\n", case.name()),
            )?;
        }
        Some((_, line)) => failures.push(format!(
            "{} did not end as `{} {}`:\n{text}{line}",
            case.name(),
            case.claim(),
            case.expected()
        )),
        None => failures.push(format!(
            "{} did not end as `{} {}`:\n{text}",
            case.name(),
            case.claim(),
            case.expected()
        )),
    }
    Ok(())
}

fn case_gate(
    gate: &ClusterGate,
    own: &Path,
    case_root: &Path,
    only_claim: Option<&str>,
    own_caps: Option<crate::Caps>,
) -> ClusterGate {
    let holder = ClusterReceipt::new(&gate.root, &gate.root, gate.library.as_deref());
    let mut sub = ClusterGate::new(case_root)
        .with_library(holder.library())
        .with_build(own.join("rocq-build"))
        .with_rocq(gate.rocq.clone())
        .with_cargo(gate.cargo.clone())
        .with_jobs(gate.jobs, own_caps.unwrap_or(gate.caps));
    sub.expected_refused.clone_from(&gate.expected_refused);
    if let Some(claim) = only_claim {
        sub = sub.with_only_claim(claim);
    }
    sub
}

pub(super) fn stage_fixture_root(
    repo_root: &Path,
    own: &Path,
    case_name: &str,
    base_name: &str,
    overlay_name: Option<&str>,
) -> Result<PathBuf, ReceiptError> {
    let case_root = own.join("root").join(case_name);
    reset_dir(&case_root)?;
    let fixtures = repo_root.join(CLUSTER_FIXTURES);
    let base_src = fixtures.join(base_name);
    let dst = case_root.join("fixture");
    copy_dir(&base_src, &dst)?;
    if let Some(spec_rel) = read_spec_directive(&base_src.join("fixture.txt"))? {
        let spec_dst = case_root.join(&spec_rel);
        copy_dir(&repo_root.join(&spec_rel), &spec_dst)?;
        strip_receipts_in(&spec_dst)?;
    }
    if let Some(ov) = overlay_name {
        copy_dir(&fixtures.join(ov), &dst)?;
        let merged_meta = read_text(&dst.join("fixture.txt"))?;
        if !merged_meta.lines().any(|l| l.trim().starts_with("base ")) {
            let mut txt = format!("base {base_name}\n");
            txt.push_str(&merged_meta);
            write_file(&dst.join("fixture.txt"), txt)?;
        }
    }
    let _base_copy = if overlay_name.is_some() {
        let bdst = case_root.join(base_name);
        copy_dir(&base_src, &bdst)?;
        strip_receipts_in(&bdst)?;
        Some(bdst)
    } else {
        None
    };
    strip_receipts_in(&dst)?;
    copy_file(&repo_root.join(ROCQ_VERSION), &case_root.join(ROCQ_VERSION))?;
    copy_file(&repo_root.join(CLUSTER), &case_root.join(CLUSTER))?;
    write_file(&case_root.join(RocqProof::AXIOMS), "")?;
    Ok(case_root)
}

fn read_spec_directive(fixture_txt: &Path) -> Result<Option<String>, ReceiptError> {
    let text = read_text(fixture_txt)?;
    for raw in text.lines() {
        let line = raw.split('#').next().unwrap_or_default().trim();
        if let Some(rest) = line.strip_prefix("spec ") {
            return Ok(Some(rest.trim().to_owned()));
        }
    }
    Ok(None)
}

pub(super) fn unlike(root: &Path) -> Result<Vec<String>, ReceiptError> {
    let mut listed = BTreeMap::new();
    let mut found = Vec::new();
    let mut prev_name: Option<String> = None;
    for line in refused(&root.join(CLUSTER))? {
        let [name, outcome, _error] = &line[..] else {
            let why = format!(
                "{CLUSTER}: `{}` is no line of three fields",
                line.join("\t")
            );
            return Err(ReceiptError::invalid(why));
        };
        if let Some(prev) = &prev_name {
            if prev.as_str() > name.as_str() {
                found.push(format!("{CLUSTER} is not sorted alphabetically at {name}"));
            }
        }
        prev_name = Some(name.clone());
        if listed.insert(name.clone(), outcome.clone()).is_some() {
            found.push(format!("{CLUSTER} lists {name} more than once"));
        }
    }
    let planted: BTreeMap<String, String> = CLUSTER_CASES
        .iter()
        .map(|c| {
            (
                c.name().to_owned(),
                format!("{} {}", c.claim(), c.expected()),
            )
        })
        .collect();
    for (name, outcome) in &listed {
        match planted.get(name) {
            None => found.push(format!(
                "{CLUSTER} lists {name}, which the gate does not run"
            )),
            Some(want) if want != outcome => found.push(format!(
                "{CLUSTER} lists {name} as `{outcome}`, the gate wants `{want}`"
            )),
            Some(_) => {}
        }
    }
    for name in planted.keys().filter(|name| !listed.contains_key(*name)) {
        found.push(format!("{CLUSTER} does not list {name}"));
    }
    let fixtures_dir = root.join(CLUSTER_FIXTURES);
    let present = folders(&fixtures_dir)?;
    for base in BASES {
        if !present.iter().any(|p| p == base) {
            found.push(format!("{CLUSTER_FIXTURES}/{base} is missing"));
        }
    }
    for name in planted.keys().filter(|name| !present.contains(name)) {
        found.push(format!("{CLUSTER_FIXTURES} has no {name}"));
    }
    for name in &present {
        if !planted.contains_key(name) && !BASES.contains(&name.as_str()) {
            found.push(format!("{CLUSTER_FIXTURES}/{name} is no case of the gate"));
        }
    }
    Ok(found)
}

fn report_failures(out: &mut impl Write, failures: &[String]) -> Result<u8, ReceiptError> {
    for failure in failures {
        emit(out, &format!("self-test failed: {failure}\n"))?;
    }
    Ok(u8::from(!failures.is_empty()))
}

pub(super) fn strip_receipts_in(dir: &Path) -> Result<(), ReceiptError> {
    for rel in [
        RocqProof::RECORD,
        CoreReceipt::RECORD,
        ClusterReceipt::RECORD,
    ] {
        strip_if_present(&dir.join(rel))?;
        strip_if_present(&dir.join(RocqProof::FOLDER).join(rel))?;
    }
    Ok(())
}

pub(super) fn reset_dir(dir: &Path) -> Result<(), ReceiptError> {
    if dir.exists() {
        std::fs::remove_dir_all(dir).map_err(|error| ReceiptError::io(dir, &error))?;
    }
    std::fs::create_dir_all(dir).map_err(|error| ReceiptError::io(dir, &error))
}

fn strip_if_present(file: &Path) -> Result<(), ReceiptError> {
    if file.is_file() {
        std::fs::remove_file(file).map_err(|error| ReceiptError::io(file, &error))?;
    }
    Ok(())
}

fn folders(folder: &Path) -> Result<Vec<String>, ReceiptError> {
    let failed = |error: std::io::Error| ReceiptError::io(folder, &error);
    let mut found = Vec::new();
    for entry in std::fs::read_dir(folder).map_err(failed)? {
        let entry = entry.map_err(failed)?;
        if entry.path().is_dir() {
            found.push(entry.file_name().to_string_lossy().into_owned());
        }
    }
    found.sort();
    Ok(found)
}

pub(super) fn copy_dir(from: &Path, to: &Path) -> Result<(), ReceiptError> {
    for file in files_below(from)? {
        copy_file(&file, &to.join(posix_relative(&file, from)))?;
    }
    Ok(())
}

pub(super) fn copy_file(from: &Path, to: &Path) -> Result<(), ReceiptError> {
    let bytes = std::fs::read(from).map_err(|error| ReceiptError::io(from, &error))?;
    write_file(to, bytes)
}

pub(super) fn write_file(file: &Path, bytes: impl AsRef<[u8]>) -> Result<(), ReceiptError> {
    let folder = file.parent().unwrap_or(file);
    std::fs::create_dir_all(folder)
        .and_then(|()| std::fs::write(file, bytes))
        .map_err(|error| ReceiptError::io(file, &error))
}
