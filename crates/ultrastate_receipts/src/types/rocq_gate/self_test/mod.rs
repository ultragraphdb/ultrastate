// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The self-test: the gate accepts the fixtures without an error and refuses each planted one.

mod case;

pub use case::{Case, CASES};

use std::collections::BTreeMap;
use std::io::Write;
use std::path::Path;

use super::{emit, ClaimName, RocqGate};
use crate::utils::hash::{files_below, posix_relative};
use crate::utils::pins::{refused, tla_rs_pin, ROCQ_VERSION};
use crate::{ClusterReceipt, CoreReceipt, ReceiptError, RocqProof, SpecPaths, ROCQ};
use case::{BASES, LEASE};

/// The folder of the fixtures, from the root.
pub(super) const FIXTURES: &str = "conformance/fixtures/rocq";
/// The `config.path` of a fixture with a TLA+ specification. The fixture itself has none, as
/// `check` takes each folder with one for a specification of the repository.
const PATHS: &str = "spec = spec\nconfig = rocq/config\nlib = spec\npaper = spec\nout = out\n";

impl RocqGate {
    /// Runs the gate on each fixture of the root and reports on `out`. Returns the exit status: 0
    /// when it proves the fixtures without an error, refuses each planted one as the list of
    /// refused errors says, and the list, the fixtures and [`CASES`] hold the same cases; else 1.
    /// An error where the gate could not run.
    pub fn self_test(&self, out: &mut impl Write) -> Result<u8, ReceiptError> {
        self.check_list()?;
        let mut failures = self.unlike()?;
        for base in BASES {
            let gate = self.on_fixture(base, None)?;
            let mut text = Vec::new();
            let proved = gate.prove(&gate.root.join("proof"), &mut text)?;
            if proved.is_proved() {
                emit(out, &format!("self-test: proved: {base}\n"))?;
            } else {
                let text = String::from_utf8_lossy(&text);
                failures.push(format!(
                    "{base}, which holds no error, was not proved:\n{text}"
                ));
            }
        }
        for case in CASES {
            if !self.root.join(FIXTURES).join(case.name()).is_dir() {
                continue;
            }
            match self.refuses(&case)? {
                Ok(line) => emit(
                    out,
                    &format!("self-test: refused: {}: {line}\n", case.name()),
                )?,
                Err(text) => failures.push(format!(
                    "{} did not end as `{}`:\n{text}",
                    case.name(),
                    wanted(&case)
                )),
            }
        }
        for failure in &failures {
            emit(out, &format!("self-test failed: {failure}\n"))?;
        }
        Ok(u8::from(!failures.is_empty()))
    }

    /// A line of the report on `case` that shows it refused as it must be, or else the report.
    fn refuses(&self, case: &Case) -> Result<Result<String, String>, ReceiptError> {
        let mut gate = self.on_fixture(case.base(), Some(case))?;
        gate.only = vec![case.claim().to_owned()];
        gate.caps = case.own_caps().unwrap_or(self.caps);
        let mut text = Vec::new();
        let ended = match gate.prove(&gate.root.join("proof"), &mut text) {
            Ok(proved) => {
                let claim = ClaimName::of(case.claim());
                let outcome = proved.outcomes().get(&claim);
                outcome.map(|outcome| (outcome.label(), outcome.to_string()))
            }
            Err(error) => Some(("cannot run", error.to_string())),
        };
        let text = String::from_utf8_lossy(&text).into_owned();
        let shows = |line: &str| line.contains(case.reason());
        Ok(match ended {
            Some((label, line)) if label == case.expected() => {
                // The claim's own line in the report names the file as well.
                if text.lines().any(shows) || shows(&line) {
                    Ok(line)
                } else {
                    Err(text + &line)
                }
            }
            Some((_, line)) => Err(text + &line),
            None => Err(text),
        })
    }

    /// A gate on a checkout of its own in the build folder, whose one proof, in the folder
    /// `proof`, is the fixture `base` with the files of `case` laid over it.
    fn on_fixture(&self, base: &str, case: Option<&Case>) -> Result<Self, ReceiptError> {
        let own = self.build.join("self-test");
        let root = own.join("root").join(base);
        if root.exists() {
            std::fs::remove_dir_all(&root).map_err(|error| ReceiptError::io(&root, &error))?;
        }
        let proof = root.join("proof");
        let fixtures = self.root.join(FIXTURES);
        copy(&fixtures.join(base), &proof)?;
        strip_if_present(&proof.join(RocqProof::FOLDER).join(RocqProof::RECORD))?;
        strip_if_present(&proof.join(CoreReceipt::FOLDER).join(CoreReceipt::RECORD))?;
        strip_if_present(
            &proof
                .join(ClusterReceipt::FOLDER)
                .join(ClusterReceipt::RECORD),
        )?;
        if let Some(case) = case {
            copy(&fixtures.join(case.name()), &proof)?;
            if let Some(removed) = case.removed() {
                let file = proof.join(removed);
                std::fs::remove_file(&file).map_err(|error| ReceiptError::io(&file, &error))?;
            }
        }
        if base != LEASE {
            write(&proof.join(SpecPaths::FILE), PATHS)?;
        }
        let version = self.root.join(ROCQ_VERSION);
        copy_file(&version, &root.join(ROCQ_VERSION))?;
        copy_file(&self.root.join(ROCQ), &root.join(ROCQ))?;
        write(&root.join(RocqProof::AXIOMS), "")?;
        let pin = format!("tla-rs = {}\n", tla_rs_pin(&self.root)?);
        write(&root.join("conformance/pins"), &pin)?;
        let library = RocqProof::new(&self.root, &self.root, self.library.as_deref()).library();
        let gate = Self::new(&root)
            .with_library(library)
            .with_build(own.join("build").join(base))
            .with_cases(proof.join("cases"))
            .with_rocq(self.rocq.clone())
            .with_jobs(self.jobs, self.caps);
        Ok(gate)
    }

    /// A sentence for each case that the list, the fixtures and [`CASES`] do not all hold, or that
    /// the list ends in another outcome.
    fn unlike(&self) -> Result<Vec<String>, ReceiptError> {
        let mut listed = BTreeMap::new();
        for line in refused(&self.root.join(ROCQ))? {
            let [name, outcome, _error] = &line[..] else {
                let why = format!("{ROCQ}: `{}` is no line of three fields", line.join("\t"));
                return Err(ReceiptError::invalid(why));
            };
            let _twice = listed.insert(name.clone(), outcome.clone());
        }
        let planted: BTreeMap<String, String> = CASES
            .iter()
            .map(|case| (case.name().to_owned(), wanted(case)))
            .collect();
        let mut found = Vec::new();
        for (name, outcome) in &listed {
            match planted.get(name) {
                None => found.push(format!("{ROCQ} lists {name}, which the gate does not run")),
                Some(wanted) if wanted != outcome => found.push(format!(
                    "{ROCQ} lists {name} as `{outcome}`, the gate wants `{wanted}`"
                )),
                Some(_) => {}
            }
        }
        for name in planted.keys().filter(|name| !listed.contains_key(*name)) {
            found.push(format!("{ROCQ} does not list {name}"));
        }
        let present = folders(&self.root.join(FIXTURES))?;
        for name in planted.keys().filter(|name| !present.contains(name)) {
            found.push(format!("{FIXTURES} has no {name}"));
        }
        for name in &present {
            if !planted.contains_key(name) && !BASES.contains(&name.as_str()) {
                found.push(format!("{FIXTURES}/{name} is no case of the gate"));
            }
        }
        Ok(found)
    }
}

/// How `case` must end, as the list writes it: the claim and the outcome.
fn wanted(case: &Case) -> String {
    format!("{} {}", case.claim(), case.expected())
}

/// The names of the folders in `folder`.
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

/// Copies every file below `from` to its path below `to`.
fn copy(from: &Path, to: &Path) -> Result<(), ReceiptError> {
    for file in files_below(from)? {
        copy_file(&file, &to.join(posix_relative(&file, from)))?;
    }
    Ok(())
}

fn strip_if_present(file: &Path) -> Result<(), ReceiptError> {
    if file.is_file() {
        std::fs::remove_file(file).map_err(|error| ReceiptError::io(file, &error))?;
    }
    Ok(())
}

fn copy_file(from: &Path, to: &Path) -> Result<(), ReceiptError> {
    let bytes = std::fs::read(from).map_err(|error| ReceiptError::io(from, &error))?;
    write(to, bytes)
}

/// Writes `bytes` to `file`, with its folders.
fn write(file: &Path, bytes: impl AsRef<[u8]>) -> Result<(), ReceiptError> {
    let folder = file.parent().unwrap_or(file);
    std::fs::create_dir_all(folder)
        .and_then(|()| std::fs::write(file, bytes))
        .map_err(|error| ReceiptError::io(file, &error))
}
