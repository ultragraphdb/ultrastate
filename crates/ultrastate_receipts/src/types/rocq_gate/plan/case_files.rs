// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::path::{Path, PathBuf};

use super::{bytes, name_of};
use crate::types::rocq_gate::proof_list::ProofList;
use crate::utils::text_files::read_text;
use crate::{NamedLine, ReceiptError, Record, RocqProof};

/// The kinds of case files that `rocq_gen` writes for each configuration, by the part of the
/// name after the configuration's.
const KINDS: [&str; 3] = ["start", "steps", "states"];

/// The files of a comparison: the cases that `rocq_gen --cases` writes into a folder.
#[derive(Clone, Debug)]
pub(in crate::types::rocq_gate) struct CaseFiles {
    files: Vec<(String, Vec<u8>)>,
    sources: Vec<NamedLine>,
}

impl CaseFiles {
    /// The file that names the case files, one a line.
    const INDEX: &'static str = "cases.txt";
    /// The file that names what the cases were computed from, as `names rocq` prints it.
    pub(in crate::types::rocq_gate) const SOURCES: &'static str = "sources.txt";

    /// The cases in `folder` for `proof`, whose `proof.txt` is `list`. The error is a sentence
    /// that says why they show nothing of the specification as it is now: there are none, they do
    /// not say what they were computed from, that has changed, or a configuration lacks a kind.
    pub(in crate::types::rocq_gate) fn read(
        folder: &Path,
        proof: &RocqProof,
        list: &ProofList,
    ) -> Result<Result<Self, String>, ReceiptError> {
        let shown = folder.display();
        let index = folder.join(Self::INDEX);
        if !index.is_file() {
            return Ok(Err(format!("no cases in {shown}: run rocq_gen --cases")));
        }
        let origin = folder.join(Self::SOURCES);
        if !origin.is_file() {
            let why = format!("the cases in {shown} have no {}", Self::SOURCES);
            return Ok(Err(why));
        }
        let given = Record::new(read_text(&origin)?).named();
        let sources = proof.compared_sources()?;
        for line in &sources {
            let (kind, name) = (line.kind(), line.name());
            match given
                .iter()
                .find(|known| (known.kind(), known.name()) == (kind, name))
            {
                Some(known) if known.value() == line.value() => {}
                Some(_) => {
                    let why =
                        format!("the cases are of an older specification: {kind} `{name}` changed");
                    return Ok(Err(why));
                }
                None => {
                    let why = format!("the cases were computed without {kind} `{name}`");
                    return Ok(Err(why));
                }
            }
        }
        let mut files = Vec::new();
        for line in read_text(&index)?.lines() {
            let name = name_of(line)?;
            if line != format!("{name}.v") {
                let why = format!("{}: `{line}` is no case file", index.display());
                return Err(ReceiptError::invalid(why));
            }
            let text = bytes(&folder.join(line))?;
            files.push((name, text));
        }
        let missing = missing(list.configurations(), &files);
        Ok(missing.map_or(Ok(Self { files, sources }), Err))
    }

    /// The name of each file without `.v`, and its bytes.
    pub(in crate::types::rocq_gate) fn files(&self) -> &[(String, Vec<u8>)] {
        &self.files
    }

    /// What the cases were computed from, with the value of each thing.
    pub(in crate::types::rocq_gate) fn sources(&self) -> &[NamedLine] {
        &self.sources
    }

    /// The kind of the case file `name`: what its number and its configuration leave.
    pub(in crate::types::rocq_gate) fn kind(name: &str) -> &str {
        let name = name.trim_end_matches(|c: char| c.is_ascii_digit() || c == '_');
        name.rsplit('_').next().unwrap_or(name)
    }
}

/// A sentence for the first of `configurations` without a file of each kind among `files`.
fn missing(configurations: &[String], files: &[(String, Vec<u8>)]) -> Option<String> {
    for configuration in configurations {
        let stem = stem(configuration);
        for kind in KINDS {
            let own = |name: &str| {
                let rest = name
                    .strip_prefix(&stem)
                    .and_then(|rest| rest.strip_prefix('_'));
                rest.is_some_and(|rest| rest.split('_').next() == Some(kind))
            };
            if !files.iter().any(|(name, _)| own(name)) {
                return Some(format!("no cases of the kind `{kind}` at {configuration}"));
            }
        }
    }
    None
}

/// The beginning of the names of a configuration's files, as `rocq_gen` forms it.
fn stem(configuration: &str) -> String {
    let stem = PathBuf::from(configuration);
    let stem = stem.file_stem().unwrap_or_default().to_string_lossy();
    let stem: String = stem
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
        .collect();
    if stem.starts_with(|c: char| c.is_ascii_alphabetic()) {
        stem
    } else {
        format!("C{stem}")
    }
}
