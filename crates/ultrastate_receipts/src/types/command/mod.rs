// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The commands of the binary `ultrastate_receipts`, parsed from its arguments.

mod command_gate;
mod command_names;
mod command_run;
mod command_write;

use std::path::{Path, PathBuf};

use crate::utils::paths::join;
use crate::{CoreGate, Kind, RocqGate, Targets, UsageError};

/// How the binary is called.
pub const USAGE: &str = "\
usage: ultrastate_receipts <command> [--root DIR] ...
  check                       compare every receipt and proof record; exit 1 on a failure
  stale [--targets WHICH]     the make targets to run, as one line of JSON (stale, all, proofs,
                              rocq, cores)
  stale --rows                the scheduled rows without a current entry, one a line
  adopt FOLDER                take over the better receipts and records kept in FOLDER
  status FILE                 the status of one receipt or record, and its problems
  write proof EXAMPLE [--module NAME]... [--print]
                              seal the proof record of EXAMPLE from the text on standard input
  write named FILE SOURCE...  seal FILE (- for standard output) from the text on standard input;
                              a SOURCE is --file KIND:NAME=PATH, --core NAME=PATH,
                              --value KIND:NAME=VALUE, --text KIND:NAME=TEXT or --pin NAME
  seal FILE                   seal the text on standard input into FILE (- for standard output)
  names model EXAMPLE CONFIG [--core NAME=PATH] [--covering]
                              the named lines of a receipt, exploration, or covering record of the
                              model CONFIG of EXAMPLE
  names scheduled             the named lines of the receipt of the scheduled models, by row
  names rocq EXAMPLE          the named lines of what the cases of EXAMPLE's Rocq translation are
                              computed from: the file sources.txt of their folder
  gate [FOLDER]... [--only NAME...] [--build DIR] [--cases DIR] [--rocq PROGRAM]
       [--jobs N] [--memory-mb N] [--seconds N]
                              prove the Rocq lemmas of each FOLDER that holds a rocq/, or of every
                              one below the root, and record them; NAME is a lemma, theorem,
                              executable or comparison; exit 0 proved, 1 not proved, 2 could not run
  gate --self-test            run the gate on conformance/fixtures/rocq; exit 1 unless it refuses
                              each error of conformance/refused/rocq.txt
  gate --core FOLDER --files DIR [--build DIR] [--rocq PROGRAM] [--rustc PROGRAM]
       [--jobs N] [--memory-mb N] [--seconds N]
                              verify the generated Rust core of FOLDER against Spec.v using lemma
                              files from DIR and seal rocq/core.receipt.md
  gate --core --self-test     run the core gate on conformance/fixtures/core; exit 1 unless it
                              refuses each error of conformance/refused/rust.txt
  pins [NAME]...              the commits the root pins, of tla-rs and tlapm unless named
check, stale, status and gate take --library DIR, the folder of the shared Rocq library, instead of the
root's rocq/lib";

/// The value of one named line of a record that `write named` writes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Source {
    /// The SHA-256 of a file.
    File(Kind, String, PathBuf),
    /// The SHA-256 of a generated crate's core, by its folder.
    Core(String, PathBuf),
    /// A value as given.
    Value(Kind, String, String),
    /// The SHA-256 of a text.
    Text(Kind, String, String),
    /// The commit of `tla-rs` or `tlapm` that the root pins, as a version.
    Pin(String),
}

/// A command of the binary, with the root of the checkout it works on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Command {
    /// Compare every receipt and proof record and print the report.
    Check {
        /// The checkout's root.
        root: PathBuf,
        /// The folder of the shared Rocq library, where it is not the root's own.
        library: Option<PathBuf>,
    },
    /// Print the entries of a workflow's matrix.
    Stale {
        /// The checkout's root.
        root: PathBuf,
        /// Which receipts the matrix holds.
        targets: Targets,
        /// The folder of the shared Rocq library, where it is not the root's own.
        library: Option<PathBuf>,
    },
    /// Take over the better receipts and records kept in a folder.
    Adopt {
        /// The checkout's root.
        root: PathBuf,
        /// The folder that holds them at their paths in the checkout.
        folder: PathBuf,
    },
    /// Print the status of one receipt or record.
    Status {
        /// The checkout's root.
        root: PathBuf,
        /// The receipt or record.
        file: PathBuf,
        /// The folder of the shared Rocq library, where it is not the root's own.
        library: Option<PathBuf>,
    },
    /// Seal the proof record of an example.
    WriteProof {
        /// The checkout's root.
        root: PathBuf,
        /// The example's folder.
        example: PathBuf,
        /// The modules of the specification the proofs reach, by name.
        modules: Vec<String>,
        /// Whether to print the record instead of writing it.
        print: bool,
    },
    /// Print the scheduled rows without a current entry.
    StaleRows {
        /// The checkout's root.
        root: PathBuf,
    },
    /// Seal the text on standard input.
    Seal {
        /// The checkout's root.
        root: PathBuf,
        /// The record's file, or `None` to print it.
        file: Option<PathBuf>,
    },
    /// Print the named lines of a receipt, exploration, or covering record of a model.
    NamesModel {
        /// The checkout's root.
        root: PathBuf,
        /// The example's folder, which holds its `config.path`.
        example: PathBuf,
        /// The model's configuration, by file name.
        configuration: String,
        /// The core's name and folder, where the record names one.
        core: Option<(String, PathBuf)>,
        /// Whether to use `conformance/refused/covering.txt` instead of `checks.txt`.
        covering: bool,
    },
    /// Print the named lines of the receipt of the scheduled models.
    NamesScheduled {
        /// The checkout's root.
        root: PathBuf,
    },
    /// Print the named lines of what the cases of a Rocq translation are computed from.
    NamesRocq {
        /// The checkout's root.
        root: PathBuf,
        /// The folder that holds the proof's `rocq/`.
        example: PathBuf,
        /// The folder of the shared Rocq library, where it is not the root's own.
        library: Option<PathBuf>,
    },
    /// Prove Rocq lemmas and record them.
    Gate {
        /// The gate on the checkout.
        gate: RocqGate,
        /// The folders that hold a `rocq/`; every one of the checkout when empty.
        folders: Vec<PathBuf>,
    },
    /// Run the Rocq gate on its fixtures.
    GateSelfTest {
        /// The gate on the checkout.
        gate: RocqGate,
    },
    /// Verify one generated Rust core and seal `rocq/core.receipt.md`.
    GateCore {
        /// The core gate on the checkout.
        gate: CoreGate,
        /// The specification folder holding `rocq/core.txt`.
        folder: PathBuf,
    },
    /// Run the core gate on its fixtures.
    GateCoreSelfTest {
        /// The core gate on the checkout.
        gate: CoreGate,
    },
    /// Print the commits the root pins.
    Pins {
        /// The checkout's root.
        root: PathBuf,
        /// The tools whose commits to print; every one when empty.
        tools: Vec<String>,
    },
    /// Seal a record whose named lines the sources give.
    WriteNamed {
        /// The checkout's root.
        root: PathBuf,
        /// The record's file, or `None` to print it.
        file: Option<PathBuf>,
        /// The named lines, in order.
        sources: Vec<Source>,
    },
}

impl Command {
    /// The command that `args`, the arguments after the binary's name, ask for. Paths are taken
    /// from `cwd`; without `--root`, the root is the nearest folder at or above `cwd` that holds
    /// a folder `conformance`.
    pub fn parse(args: &[String], cwd: &Path) -> Result<Self, UsageError> {
        let mut args: Vec<&str> = args.iter().map(String::as_str).collect();
        let root = match take_option(&mut args, "--root")? {
            Some(root) => join(cwd, root),
            None => default_root(cwd)?,
        };
        let path = |text: &str| join(cwd, text);
        let library = take_library(&mut args)?.map(path);
        let command = match args.as_slice() {
            ["check"] => Self::Check { root, library },
            ["stale", "--rows"] => Self::StaleRows { root },
            ["seal", file] => Self::Seal {
                root,
                file: (*file != "-").then(|| path(file)),
            },
            ["names", "scheduled"] => Self::NamesScheduled { root },
            ["names", "rocq", example] => Self::NamesRocq {
                root,
                example: path(example),
                library,
            },
            ["gate", rest @ ..] => command_gate::parse(&root, library, rest, cwd)?,
            ["pins", tools @ ..] => Self::Pins {
                root,
                tools: tools.iter().map(|&tool| tool.to_owned()).collect(),
            },
            ["names", "model", example, configuration, rest @ ..] => {
                names_model(root, example, configuration, rest, cwd)?
            }
            ["stale", rest @ ..] => {
                let mut rest = rest.to_vec();
                let targets = take_option(&mut rest, "--targets")?.unwrap_or("stale");
                no_more(&rest)?;
                Self::Stale {
                    root,
                    targets: Targets::parse(targets)?,
                    library,
                }
            }
            ["adopt", folder] => Self::Adopt {
                root,
                folder: path(folder),
            },
            ["status", file] => Self::Status {
                root,
                file: path(file),
                library,
            },
            ["write", "proof", example, rest @ ..] => write_proof(root, path(example), rest)?,
            ["write", "named", file, rest @ ..] => {
                let file = (*file != "-").then(|| path(file));
                let sources = sources(rest, cwd)?;
                Self::WriteNamed {
                    root,
                    file,
                    sources,
                }
            }
            _ => return Err(UsageError::new(USAGE)),
        };
        Ok(command)
    }
}

/// The command `write proof` of `example`, with the options `rest`.
fn write_proof(root: PathBuf, example: PathBuf, rest: &[&str]) -> Result<Command, UsageError> {
    let mut rest = rest.to_vec();
    let print = take_flag(&mut rest, "--print");
    let mut modules = Vec::new();
    while let Some(module) = take_option(&mut rest, "--module")? {
        modules.push(module.to_owned());
    }
    no_more(&rest)?;
    Ok(Command::WriteProof {
        root,
        example,
        modules,
        print,
    })
}

/// The command `names model` of `example` and `configuration`, with the options `rest`.
fn names_model(
    root: PathBuf,
    example: &str,
    configuration: &str,
    rest: &[&str],
    cwd: &Path,
) -> Result<Command, UsageError> {
    let mut rest = rest.to_vec();
    let covering = take_flag(&mut rest, "--covering");
    let core = match take_option(&mut rest, "--core")? {
        Some(value) => {
            let (name, folder) = value.split_once('=').ok_or_else(|| missing_equals(value))?;
            Some((name.to_owned(), join(cwd, folder)))
        }
        None => None,
    };
    no_more(&rest)?;
    let example = join(cwd, example);
    let configuration = configuration.to_owned();
    Ok(Command::NamesModel {
        root,
        example,
        configuration,
        core,
        covering,
    })
}

/// The nearest folder at or above `cwd` that holds a folder `conformance`.
fn default_root(cwd: &Path) -> Result<PathBuf, UsageError> {
    cwd.ancestors()
        .find(|folder| folder.join("conformance").is_dir())
        .map(Path::to_path_buf)
        .ok_or_else(|| {
            UsageError::new("no --root, and no folder `conformance` at or above this one")
        })
}

/// Removes the first `name` with its value from `args` and returns the value.
fn take_option<'a>(args: &mut Vec<&'a str>, name: &str) -> Result<Option<&'a str>, UsageError> {
    let Some(at) = args.iter().position(|arg| *arg == name) else {
        return Ok(None);
    };
    let Some(&value) = args.get(at + 1) else {
        return Err(UsageError::new(format!("{name} needs a value")));
    };
    let _removed: Vec<&str> = args.drain(at..at + 2).collect();
    Ok(Some(value))
}

/// Removes `--library` with its value from `args` and returns the value; an error where the
/// command reads no Rocq record.
fn take_library<'a>(args: &mut Vec<&'a str>) -> Result<Option<&'a str>, UsageError> {
    let library = take_option(args, "--library")?;
    let compares = matches!(args.first(), Some(&("check" | "stale" | "status" | "gate")))
        && args[..] != ["stale", "--rows"]
        || args.starts_with(&["names", "rocq"]);
    if library.is_some() && !compares {
        let why = "--library goes with check, stale, status, gate and names rocq";
        return Err(UsageError::new(why));
    }
    Ok(library)
}

/// Removes every `name` from `args`, and whether there was one.
fn take_flag(args: &mut Vec<&str>, name: &str) -> bool {
    let before = args.len();
    args.retain(|arg| *arg != name);
    args.len() != before
}

/// An error unless `args` is empty.
fn no_more(args: &[&str]) -> Result<(), UsageError> {
    match args.first() {
        None => Ok(()),
        Some(arg) => Err(UsageError::new(format!(
            "unknown argument `{arg}`\n{USAGE}"
        ))),
    }
}

/// The sources of `write named`, in order.
fn sources(args: &[&str], cwd: &Path) -> Result<Vec<Source>, UsageError> {
    let mut found = Vec::new();
    for pair in args.chunks(2) {
        let [option, value] = *pair else {
            return Err(UsageError::new(format!("{} needs a value", pair[0])));
        };
        found.push(match option {
            "--file" => {
                let (kind, name, path) = kind_name_value(value)?;
                Source::File(kind, name, join(cwd, path))
            }
            "--core" => {
                let (name, path) = value.split_once('=').ok_or_else(|| missing_equals(value))?;
                Source::Core(name.to_owned(), join(cwd, path))
            }
            "--value" => {
                let (kind, name, given) = kind_name_value(value)?;
                Source::Value(kind, name, given)
            }
            "--text" => {
                let (kind, name, text) = kind_name_value(value)?;
                Source::Text(kind, name, text)
            }
            "--pin" => Source::Pin(value.to_owned()),
            _ => {
                return Err(UsageError::new(format!(
                    "unknown argument `{option}`\n{USAGE}"
                )))
            }
        });
    }
    Ok(found)
}

/// `KIND:NAME=VALUE` split into its parts; the kind is one a record names.
fn kind_name_value(text: &str) -> Result<(Kind, String, String), UsageError> {
    let (kind, rest) = text
        .split_once(':')
        .ok_or_else(|| UsageError::new(format!("`{text}` is not KIND:NAME=VALUE")))?;
    let kind = Kind::parse(kind).ok_or_else(|| UsageError::new(format!("`{kind}` is no kind")))?;
    let (name, value) = rest.split_once('=').ok_or_else(|| missing_equals(text))?;
    Ok((kind, name.to_owned(), value.to_owned()))
}

/// The error of a source without `=`.
fn missing_equals(text: &str) -> UsageError {
    UsageError::new(format!("`{text}` has no `=`"))
}
