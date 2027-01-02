// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Command-line entry point for `rust_gen`.

use std::path::{Path, PathBuf};

use ultrastate_rust::{
    check_lemmas_on_disk, emit_check_rs, emit_lemmas, emit_rust_crate, plan_arm_cases,
    rocq_arm_reads, verify_reads, write_lemmas_to_dir, CoreDomains, CoreList, CoreShape,
    ManifestMode, RocqReader, RocqTool, RustGenError, DEFAULT_ARM_BUDGET,
};

#[derive(Debug)]
struct CliArgs {
    rocq_folder: PathBuf,
    check_only: bool,
    lemmas_only: bool,
    files_dir: Option<PathBuf>,
    manifest_mode: ManifestMode,
    root: Option<PathBuf>,
    library: Option<PathBuf>,
}

fn parse_args(raw: &[String]) -> Result<CliArgs, RustGenError> {
    let mut rocq_folder: Option<PathBuf> = None;
    let mut check_only = false;
    let mut lemmas_only = false;
    let mut files_dir: Option<PathBuf> = None;
    let mut manifest_mode = ManifestMode::Workspace;
    let mut root: Option<PathBuf> = None;
    let mut library: Option<PathBuf> = None;
    let mut idx = 0usize;
    while idx < raw.len() {
        let arg = &raw[idx];
        if arg == "--check" {
            check_only = true;
        } else if arg == "--lemmas-only" {
            lemmas_only = true;
        } else if let Some(dir) = arg.strip_prefix("--files=") {
            if dir.is_empty() {
                return Err(RustGenError::new("missing value for --files="));
            }
            files_dir = Some(PathBuf::from(dir));
        } else if arg == "--manifest=standalone" {
            manifest_mode = ManifestMode::Standalone;
        } else if arg == "--root" {
            idx += 1;
            let val = raw
                .get(idx)
                .ok_or_else(|| RustGenError::new("missing value for --root"))?;
            root = Some(PathBuf::from(val));
        } else if arg == "--library" {
            idx += 1;
            let val = raw
                .get(idx)
                .ok_or_else(|| RustGenError::new("missing value for --library"))?;
            library = Some(PathBuf::from(val));
        } else if arg.starts_with("--") {
            return Err(RustGenError::new(format!("unknown flag `{arg}`")));
        } else if rocq_folder.is_none() {
            rocq_folder = Some(PathBuf::from(arg));
        } else {
            return Err(RustGenError::new(format!("unexpected argument `{arg}`")));
        }
        idx += 1;
    }
    if lemmas_only && files_dir.is_none() {
        return Err(RustGenError::new("--lemmas-only requires --files=DIR"));
    }
    if lemmas_only && check_only {
        return Err(RustGenError::new(
            "--lemmas-only cannot be combined with --check",
        ));
    }
    let rocq_folder = rocq_folder.ok_or_else(|| {
        RustGenError::new(
            "usage: rust_gen [--check] [--lemmas-only] [--files=DIR] [--manifest=standalone] [--root DIR] [--library DIR] <folder>/rocq",
        )
    })?;
    Ok(CliArgs {
        rocq_folder,
        check_only,
        lemmas_only,
        files_dir,
        manifest_mode,
        root,
        library,
    })
}

fn run(args: &CliArgs) -> Result<(), RustGenError> {
    let core_txt_path = args.rocq_folder.join("core.txt");
    let core_text = std::fs::read_to_string(&core_txt_path)
        .map_err(|e| RustGenError::at(core_txt_path.display().to_string(), e.to_string()))?;
    let core_list = CoreList::parse(&core_text)?;
    let tool = RocqTool::find(
        &args.rocq_folder,
        args.root.as_deref(),
        args.library.as_deref(),
    )?;
    let spec = RocqReader::new(tool).read_spec(&args.rocq_folder, &core_list)?;
    let shape = CoreShape::validate(&spec)?;
    let domains = CoreDomains::analyze(&spec, &shape, &core_list)?;
    let expected_reads = rocq_arm_reads(&spec, &shape)?;
    if args.lemmas_only {
        let dir = args
            .files_dir
            .as_deref()
            .ok_or_else(|| RustGenError::new("--lemmas-only requires --files=DIR"))?;
        let plans = plan_arm_cases(&shape, &domains, &expected_reads, DEFAULT_ARM_BUDGET)?;
        let lemmas = emit_lemmas(&spec, &shape, &domains, &expected_reads, &plans)?;
        return write_lemmas_to_dir(dir, &lemmas);
    }
    let mut emitted = emit_rust_crate(&spec, &shape, &domains, &core_list, args.manifest_mode)?;
    verify_reads(&emitted, &domains, &expected_reads)?;
    let (check_rs, plans) = emit_check_rs(
        core_list.crate_name(),
        &spec,
        &shape,
        &domains,
        &expected_reads,
        DEFAULT_ARM_BUDGET,
    )?;
    emitted.insert_file("src/bin/check.rs".to_owned(), check_rs);
    let out_dir = resolve_out_dir(&args.rocq_folder, core_list.crate_name());
    if let Some(dir) = &args.files_dir {
        let lemmas = emit_lemmas(&spec, &shape, &domains, &expected_reads, &plans)?;
        if args.check_only {
            check_on_disk(&out_dir, emitted.files())?;
            check_lemmas_on_disk(dir, &lemmas)
        } else {
            write_to_disk(&out_dir, emitted.files())?;
            write_lemmas_to_dir(dir, &lemmas)
        }
    } else if args.check_only {
        check_on_disk(&out_dir, emitted.files())
    } else {
        write_to_disk(&out_dir, emitted.files())
    }
}

fn resolve_out_dir(rocq_folder: &Path, crate_name: &str) -> PathBuf {
    let folder = if rocq_folder.file_name() == Some(std::ffi::OsStr::new("rocq")) {
        rocq_folder
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or_else(|| Path::new("."))
    } else {
        rocq_folder
    };
    folder.join("out").join(crate_name)
}

fn check_on_disk(
    out_dir: &Path,
    files: &std::collections::BTreeMap<String, String>,
) -> Result<(), RustGenError> {
    for (rel, expected) in files {
        let path = out_dir.join(rel);
        let actual = std::fs::read_to_string(&path).map_err(|_| {
            RustGenError::at(
                path.display().to_string(),
                "generated file is missing on disk",
            )
        })?;
        if actual != *expected {
            return Err(RustGenError::at(
                path.display().to_string(),
                "generated file differs from disk (--check)",
            ));
        }
    }
    Ok(())
}

fn write_to_disk(
    out_dir: &Path,
    files: &std::collections::BTreeMap<String, String>,
) -> Result<(), RustGenError> {
    for (rel, content) in files {
        let path = out_dir.join(rel);
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|e| RustGenError::at(parent.display().to_string(), e.to_string()))?;
        }
        std::fs::write(&path, content)
            .map_err(|e| RustGenError::at(path.display().to_string(), e.to_string()))?;
    }
    Ok(())
}

fn main() {
    let raw: Vec<String> = std::env::args().skip(1).collect();
    let args = match parse_args(&raw) {
        Ok(parsed) => parsed,
        Err(err) => {
            eprintln!("rust_gen: {err}");
            std::process::exit(2);
        }
    };
    if let Err(err) = run(&args) {
        eprintln!("rust_gen: {err}");
        std::process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::{parse_args, resolve_out_dir};
    use std::path::{Path, PathBuf};

    #[test]
    fn test_parse_lemmas_only() {
        let raw: Vec<String> = ["--lemmas-only", "--files=/tmp/out", "a/rocq"]
            .map(str::to_owned)
            .to_vec();
        let parsed = parse_args(&raw).unwrap();
        assert!(parsed.lemmas_only);
        assert_eq!(parsed.files_dir, Some(PathBuf::from("/tmp/out")));
        assert_eq!(parsed.rocq_folder, PathBuf::from("a/rocq"));

        let missing_files: Vec<String> = ["--lemmas-only", "a/rocq"].map(str::to_owned).to_vec();
        assert!(parse_args(&missing_files)
            .unwrap_err()
            .to_string()
            .contains("--lemmas-only requires --files=DIR"));

        let with_check: Vec<String> = ["--lemmas-only", "--check", "--files=/tmp/out", "a/rocq"]
            .map(str::to_owned)
            .to_vec();
        assert!(parse_args(&with_check)
            .unwrap_err()
            .to_string()
            .contains("--lemmas-only cannot be combined with --check"));
    }

    #[test]
    fn test_resolve_out_dir_forms() {
        assert_eq!(
            resolve_out_dir(Path::new("a/b/rocq"), "c"),
            PathBuf::from("a/b/out/c")
        );
        assert_eq!(
            resolve_out_dir(Path::new("rocq"), "c"),
            PathBuf::from("./out/c")
        );
        assert_eq!(
            resolve_out_dir(Path::new("./rocq"), "c"),
            PathBuf::from("./out/c")
        );
        assert_eq!(
            resolve_out_dir(Path::new("/rocq"), "c"),
            PathBuf::from("/out/c")
        );
        assert_eq!(
            resolve_out_dir(Path::new("a/rocq/"), "c"),
            PathBuf::from("a/out/c")
        );
        assert_eq!(
            resolve_out_dir(Path::new("a/spec"), "c"),
            PathBuf::from("a/spec/out/c")
        );
    }
}
