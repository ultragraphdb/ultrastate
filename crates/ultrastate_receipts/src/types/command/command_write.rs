// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Writing a record: its named lines filled in from the checkout, and the record sealed.

use std::path::Path;

use super::command_run::canonical_file;
use super::Source;
use crate::utils::hash::{core_sha256, sha256, sha256_of};
use crate::utils::pins::{pin, TOOLS};
use crate::utils::text_files::write_whole;
use crate::{Kind, NamedLine, ProofRecord, ReceiptError, Record};

/// The line of a record's text that the named lines take the place of.
pub const SOURCES: &str = "{sources}";

/// `template` with its one line [`SOURCES`] replaced by `lines`, one per line.
pub fn fill(template: &str, lines: &[NamedLine]) -> Result<String, ReceiptError> {
    let marker = format!("{SOURCES}\n");
    let starts: Vec<usize> = template
        .match_indices(&marker)
        .map(|(at, _)| at)
        .filter(|at| *at == 0 || template.as_bytes()[at - 1] == b'\n')
        .collect();
    let [at] = starts[..] else {
        let why = format!("the text holds {} lines `{SOURCES}`, not one", starts.len());
        return Err(ReceiptError::invalid(why));
    };
    let named: String = lines.iter().map(|line| format!("{line}\n")).collect();
    Ok(format!(
        "{}{named}{}",
        &template[..at],
        &template[at + marker.len()..]
    ))
}

/// The proof record of `example`, sealed from `template` with the sources of the proofs, which
/// reach the specification's `modules`: printed when `print`, else written to the record's file
/// and nothing printed.
pub fn write_proof(
    root: &Path,
    example: &Path,
    modules: &[String],
    template: &str,
    print: bool,
) -> Result<String, ReceiptError> {
    let record = ProofRecord::new(canonical_file(example));
    let text = Record::seal(&fill(template, &record.sources(modules, root)?)?)?;
    if print {
        return Ok(text);
    }
    write_whole(&record.file(), text.as_bytes())?;
    Ok(String::new())
}

/// The record sealed from `template` with the named lines that `sources` give: written to `file`
/// and nothing printed, or printed without a file.
pub fn write_named(
    root: &Path,
    file: Option<&Path>,
    sources: &[Source],
    template: &str,
) -> Result<String, ReceiptError> {
    let mut lines = Vec::new();
    for source in sources {
        lines.push(named_line(root, source)?);
    }
    let text = Record::seal(&fill(template, &lines)?)?;
    let Some(file) = file else {
        return Ok(text);
    };
    write_whole(file, text.as_bytes())?;
    Ok(String::new())
}

/// The named line that `source` gives in the checkout at `root`; an error for a file, a crate or
/// a pin the checkout lacks.
fn named_line(root: &Path, source: &Source) -> Result<NamedLine, ReceiptError> {
    let lacks =
        |what: &Path| ReceiptError::invalid(format!("the checkout has no {}", what.display()));
    Ok(match source {
        Source::File(kind, name, path) => {
            NamedLine::new(*kind, name, sha256_of(path)?.ok_or_else(|| lacks(path))?)
        }
        Source::Core(name, path) => NamedLine::new(
            Kind::Core,
            name,
            core_sha256(path)?.ok_or_else(|| lacks(path))?,
        ),
        Source::Value(kind, name, value) => NamedLine::new(*kind, name, value),
        Source::Text(kind, name, text) => NamedLine::new(*kind, name, sha256(text)),
        Source::Pin(tool) => NamedLine::new(Kind::Version, tool, pin(root, tool)?),
    })
}

/// One line `<tool> = <commit>` for each of `tools` that the root pins, every tool when empty, as
/// `conformance/pins` holds them.
pub fn pins(root: &Path, tools: &[String]) -> Result<String, ReceiptError> {
    let all = TOOLS.map(str::to_owned);
    let tools = if tools.is_empty() { &all } else { tools };
    tools
        .iter()
        .map(|tool| Ok(format!("{tool} = {}\n", pin(root, tool)?)))
        .collect()
}

/// `text` sealed: written to `file` and nothing printed, or printed without a file.
pub fn seal(file: Option<&Path>, text: &str) -> Result<String, ReceiptError> {
    let sealed = Record::seal(text)?;
    let Some(file) = file else {
        return Ok(sealed);
    };
    write_whole(file, sealed.as_bytes())?;
    Ok(String::new())
}
