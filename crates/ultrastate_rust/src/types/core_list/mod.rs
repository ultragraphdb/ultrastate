// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

mod cluster;

pub use cluster::{ClusterDirectives, SearchMode, StillMode};

use std::path::Path;

use crate::RustGenError;

/// A constant argument supplied on the `instance` line of `rocq/core.txt`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum InstanceArg {
    /// A signed integer within `i32`.
    Int(i32),
    /// A boolean constant (`true` or `false`).
    Bool(bool),
}

impl InstanceArg {
    /// Formats the argument as a Gallina literal.
    #[must_use]
    pub fn to_gallina(&self) -> String {
        match self {
            Self::Int(value) if *value < 0 => format!("({value})"),
            Self::Int(value) => value.to_string(),
            Self::Bool(true) => "true".to_owned(),
            Self::Bool(false) => "false".to_owned(),
        }
    }
}

/// Parsed contents of `rocq/core.txt` (`crate`, first `instance`, and cluster directives).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CoreList {
    crate_name: String,
    constructor: String,
    args: Vec<InstanceArg>,
    extra_instances: usize,
    cluster: ClusterDirectives,
}

impl CoreList {
    /// Reads and parses `<rocq_folder>/core.txt`.
    ///
    /// # Errors
    /// Returns [`RustGenError`] if the file cannot be read or fails [`CoreList::parse`].
    pub fn read(rocq_folder: &Path) -> Result<Self, RustGenError> {
        let path = rocq_folder.join("core.txt");
        let text = std::fs::read_to_string(&path)
            .map_err(|error| RustGenError::at(path.display().to_string(), error.to_string()))?;
        Self::parse(&text)
    }

    /// Parses the text of `core.txt`, validating cluster directives and passing over `restart`.
    ///
    /// # Errors
    /// Returns [`RustGenError`] for a missing `crate` or `instance` line, duplicate single-valued
    /// directive, unknown directive, invalid cluster directive, or malformed/out-of-`i32`
    /// `instance` argument.
    pub fn parse(text: &str) -> Result<Self, RustGenError> {
        let mut crate_name: Option<String> = None;
        let mut instance: Option<(String, Vec<InstanceArg>)> = None;
        let mut extra_instances = 0usize;
        let mut cluster = ClusterDirectives::default();

        for (index, raw) in text.lines().enumerate() {
            let line_no = index + 1;
            let trimmed = raw.split('#').next().unwrap_or("").trim();
            if trimmed.is_empty() {
                continue;
            }
            let parts: Vec<&str> = trimmed.split_whitespace().collect();
            let Some((&head, rest)) = parts.split_first() else {
                continue;
            };
            if head == "restart" || cluster.parse_directive(head, rest, line_no)? {
                continue;
            }
            match head {
                "crate" => parse_crate(rest, line_no, &mut crate_name)?,
                "instance" => {
                    if instance.is_none() {
                        instance = Some(parse_instance(rest, line_no)?);
                    } else {
                        let _ignored = parse_instance(rest, line_no)?;
                        extra_instances += 1;
                    }
                }
                _ => {
                    return Err(RustGenError::at(
                        format!("core.txt:{line_no}"),
                        format!("unknown directive `{head}`"),
                    ));
                }
            }
        }

        cluster.finalize()?;
        let crate_name = crate_name
            .ok_or_else(|| RustGenError::at("core.txt", "missing required `crate` line"))?;
        let (constructor, args) = instance
            .ok_or_else(|| RustGenError::at("core.txt", "missing required `instance` line"))?;
        Ok(Self {
            crate_name,
            constructor,
            args,
            extra_instances,
            cluster,
        })
    }

    /// Validated cluster and covering-search directives.
    #[must_use]
    pub const fn cluster(&self) -> &ClusterDirectives {
        &self.cluster
    }

    /// The generated Rust crate name.
    #[must_use]
    pub fn crate_name(&self) -> &str {
        &self.crate_name
    }

    /// The `Constants` constructor named on the first `instance` line.
    #[must_use]
    pub fn constructor(&self) -> &str {
        &self.constructor
    }

    /// The arguments on the first `instance` line.
    #[must_use]
    pub fn args(&self) -> &[InstanceArg] {
        &self.args
    }

    /// The number of additional `instance` lines after the first.
    #[must_use]
    pub fn extra_instances(&self) -> usize {
        self.extra_instances
    }

    /// Formats the first `instance` as a Gallina constructor application.
    #[must_use]
    pub fn instance_gallina(&self) -> String {
        let mut out = format!("Proof.Spec.{}", self.constructor);
        for arg in &self.args {
            out.push(' ');
            out.push_str(&arg.to_gallina());
        }
        out
    }
}

fn parse_crate(
    rest: &[&str],
    line_no: usize,
    slot: &mut Option<String>,
) -> Result<(), RustGenError> {
    let place = format!("core.txt:{line_no}");
    if slot.is_some() {
        return Err(RustGenError::at(place, "duplicate `crate` line"));
    }
    let [name] = rest else {
        return Err(RustGenError::at(place, "`crate` expects exactly one name"));
    };
    let valid = !name.is_empty()
        && *name != "_"
        && name
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || ch == '_')
        && !name.starts_with(|ch: char| ch.is_ascii_digit());
    if !valid {
        return Err(RustGenError::at(
            place,
            format!("invalid crate name `{name}`"),
        ));
    }
    *slot = Some((*name).to_owned());
    Ok(())
}

fn parse_instance(
    rest: &[&str],
    line_no: usize,
) -> Result<(String, Vec<InstanceArg>), RustGenError> {
    let place = format!("core.txt:{line_no}");
    let Some((&constructor, raw_args)) = rest.split_first() else {
        return Err(RustGenError::at(
            place,
            "`instance` expects a constructor name and arguments",
        ));
    };
    let valid_ctor = !constructor.is_empty()
        && constructor != "_"
        && constructor
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || ch == '_' || ch == '\'')
        && constructor.starts_with(|ch: char| ch.is_ascii_alphabetic() || ch == '_');
    if !valid_ctor {
        return Err(RustGenError::at(
            place,
            format!("invalid constructor name `{constructor}`"),
        ));
    }
    let mut args = Vec::with_capacity(raw_args.len());
    for raw in raw_args {
        let arg = match *raw {
            "true" | "TRUE" => InstanceArg::Bool(true),
            "false" | "FALSE" => InstanceArg::Bool(false),
            num => {
                let value = num.parse::<i64>().map_err(|_| {
                    RustGenError::at(place.clone(), format!("invalid instance argument `{num}`"))
                })?;
                let narrowed = i32::try_from(value).map_err(|_| {
                    RustGenError::at(place.clone(), format!("constant `{num}` is past i32"))
                })?;
                InstanceArg::Int(narrowed)
            }
        };
        args.push(arg);
    }
    Ok((constructor.to_owned(), args))
}
