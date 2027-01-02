// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Running a command of the binary.

use std::io::{Read, Write};
use std::path::{Path, PathBuf};

use super::command_names::names_of_model;
use super::command_write::{pins, seal, write_named, write_proof};
use crate::utils::paths::join;
use crate::{
    Checkout, Command, CoreReceipt, CrateReceipt, NamedLine, ProofRecord, ReceiptError, RocqProof,
    ScheduledReceipt,
};

impl Command {
    /// Runs the command: reads the text of a record to write from `input`, prints what it
    /// reports on `out` and what it took over on `errors`, and returns the exit status, 1 when
    /// the comparison fails.
    pub fn run(
        &self,
        input: &mut impl Read,
        out: &mut impl Write,
        errors: &mut impl Write,
    ) -> Result<u8, ReceiptError> {
        let mut text = String::new();
        match self {
            Self::Check { root, library } => {
                let checkout = Checkout::open(root)?.with_library(library.clone());
                return check(&checkout, out);
            }
            Self::Stale {
                root,
                targets,
                library,
            } => {
                let checkout = Checkout::open(root)?.with_library(library.clone());
                text = format!("{}\n", checkout.targets(*targets)?);
            }
            Self::Adopt { root, folder } => {
                for line in Checkout::open(root)?.adopt(folder)? {
                    emit(errors, &format!("{line}\n"))?;
                }
            }
            Self::Status {
                root,
                file,
                library,
            } => text = status(&canonical(root)?, file, library.as_deref())?,
            Self::StaleRows { root } => {
                let compared = ScheduledReceipt::new(canonical(root)?).compare()?;
                text = compared
                    .stale_rows()
                    .iter()
                    .map(|id| format!("{id}\n"))
                    .collect();
            }
            Self::Seal { file, .. } => text = seal(file.as_deref(), &read_input(input)?)?,
            Self::NamesModel {
                root,
                example,
                configuration,
                core,
                covering,
            } => text = run_names_model(root, example, configuration, core.as_ref(), *covering)?,
            Self::NamesScheduled { root } => {
                text = ScheduledReceipt::new(canonical(root)?).names()?
            }
            Self::NamesRocq { .. }
            | Self::Gate { .. }
            | Self::GateSelfTest { .. }
            | Self::GateCore { .. }
            | Self::GateCoreSelfTest { .. } => return self.run_rocq(out, errors),
            Self::Pins { root, tools } => text = pins(&canonical(root)?, tools)?,
            Self::WriteProof {
                root,
                example,
                modules,
                print,
            } => {
                let template = read_input(input)?;
                text = write_proof(&canonical(root)?, example, modules, &template, *print)?;
            }
            Self::WriteNamed {
                root,
                file,
                sources,
            } => {
                let template = read_input(input)?;
                text = write_named(&canonical(root)?, file.as_deref(), sources, &template)?;
            }
        }
        emit(out, &text)?;
        Ok(0)
    }

    /// Runs one of the commands on Rocq proofs, as [`Self::run`] does.
    fn run_rocq(&self, out: &mut impl Write, errors: &mut impl Write) -> Result<u8, ReceiptError> {
        if let Self::NamesRocq {
            root,
            example,
            library,
        } = self
        {
            let proof = RocqProof::new(canonical(example)?, &canonical(root)?, library.as_deref());
            emit(out, &lines(&proof.compared_sources()?))?;
        }
        if let Self::Gate { gate, folders } = self {
            return could_run(gate.run(folders, out), errors);
        }
        if let Self::GateSelfTest { gate } = self {
            return could_run(gate.self_test(out), errors);
        }
        if let Self::GateCore { gate, folder } = self {
            return could_run(gate.run(folder, out), errors);
        }
        if let Self::GateCoreSelfTest { gate } = self {
            return could_run(gate.self_test(out), errors);
        }
        Ok(0)
    }
}

/// Runs `names model` with `root` and `example` canonicalized.
fn run_names_model(
    root: &Path,
    example: &Path,
    configuration: &str,
    core: Option<&(String, PathBuf)>,
    covering: bool,
) -> Result<String, ReceiptError> {
    let example = canonical_file(example);
    names_of_model(&canonical(root)?, &example, configuration, core, covering)
}

/// Prints the report of `checkout` and its failures; 1 when there are any.
fn check(checkout: &Checkout, out: &mut impl Write) -> Result<u8, ReceiptError> {
    let report = checkout.report()?;
    let mut text = report.text().to_owned();
    let failures = report.failures();
    if !failures.is_empty() {
        text.push_str(&format!("\ncheck-receipts failed ({}):\n", failures.len()));
        for line in failures {
            text.push_str(&format!("  {line}\n"));
        }
    }
    emit(out, &text)?;
    Ok(u8::from(!failures.is_empty()))
}

/// The exit status of a gate: 2, and its error on `errors`, where it could not run.
fn could_run(ended: Result<u8, ReceiptError>, errors: &mut impl Write) -> Result<u8, ReceiptError> {
    ended.or_else(|error| {
        emit(errors, &format!("rocq gate: {error}\n"))?;
        Ok(2)
    })
}

/// Each of `named` on a line.
fn lines(named: &[NamedLine]) -> String {
    named.iter().map(|line| format!("{line}\n")).collect()
}

/// The status of the receipt or record `file` and one line for each problem, that of a Rocq proof
/// over the shared library in the folder `library`, or the root's own.
fn status(root: &Path, file: &Path, library: Option<&Path>) -> Result<String, ReceiptError> {
    let file = canonical_file(file);
    let in_proof = file
        .parent()
        .and_then(Path::file_name)
        .is_some_and(|name| name == "proof");
    let comparison = if file == join(root, ScheduledReceipt::FILE) {
        ScheduledReceipt::new(root).compare()?
    } else if in_proof
        && file
            .file_name()
            .is_some_and(|name| name == ProofRecord::RECORD)
    {
        let example = file.parent().and_then(Path::parent).unwrap_or(root);
        ProofRecord::new(example).compare(root)?
    } else if let Some(proof) = RocqProof::of_record(&file, root, library) {
        proof.compare()?
    } else if let Some(core) = CoreReceipt::of_record(&file, root, library) {
        core.compare()?
    } else {
        CrateReceipt::new(&file).compare(root)?
    };
    let mut text = format!("{}\n", comparison.status());
    for problem in comparison.problems() {
        text.push_str(&format!("{problem}\n"));
    }
    Ok(text)
}

/// `root` as an absolute path without links.
fn canonical(root: &Path) -> Result<PathBuf, ReceiptError> {
    root.canonicalize()
        .map_err(|error| ReceiptError::io(root, &error))
}

/// `file` with the links of its folder resolved, whether or not the file exists.
pub(super) fn canonical_file(file: &Path) -> PathBuf {
    let folder = file.parent().and_then(|parent| parent.canonicalize().ok());
    match (folder, file.file_name()) {
        (Some(folder), Some(name)) => folder.join(name),
        _ => file.to_path_buf(),
    }
}

/// The whole of `input` as text.
fn read_input(input: &mut impl Read) -> Result<String, ReceiptError> {
    let mut text = String::new();
    let _length = input
        .read_to_string(&mut text)
        .map_err(|error| ReceiptError::io(Path::new("standard input"), &error))?;
    Ok(text)
}

/// Writes `text` to `out`.
fn emit(out: &mut impl Write, text: &str) -> Result<(), ReceiptError> {
    out.write_all(text.as_bytes())
        .map_err(|error| ReceiptError::io(Path::new("standard output"), &error))
}
