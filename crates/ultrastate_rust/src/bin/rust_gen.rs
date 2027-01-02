// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Command-line entry point for `rust_gen`.

use std::path::{Path, PathBuf};
use std::process::Command;

use ultrastate_rust::{
    check_covering_on_disk, check_lemmas_on_disk, check_text_on_disk, emit_check_rs,
    emit_cluster_check_bin, emit_covering, emit_lemmas, emit_rust_crate_with_sweep, emit_text_v,
    plan_arm_cases, rocq_arm_reads, verify_reads, write_covering_to_dir, write_lemmas_to_dir,
    write_text_to_dir, ClusterSchema, CoreDomains, CoreList, CoreShape, ManifestMode, RocqReader,
    RocqTool, RustGenError, SearchMode, SweepDep, DEFAULT_ARM_BUDGET,
};

#[derive(Debug)]
struct CliArgs {
    rocq_folder: PathBuf,
    check_only: bool,
    lemmas_only: bool,
    files_dir: Option<PathBuf>,
    manifest_mode: ManifestMode,
    sweep_path: Option<String>,
    sweep_rev: Option<String>,
    root: Option<PathBuf>,
    library: Option<PathBuf>,
}

fn take_opt(
    raw: &[String],
    idx: &mut usize,
    arg: &str,
    flag: &str,
) -> Result<Option<String>, RustGenError> {
    if arg == flag {
        *idx += 1;
        return raw
            .get(*idx)
            .cloned()
            .ok_or_else(|| RustGenError::new(format!("missing value for {flag}")))
            .map(Some);
    }
    if let Some(rest) = arg.strip_prefix(&format!("{flag}=")) {
        if rest.is_empty() {
            return Err(RustGenError::new(format!("missing value for {flag}=")));
        }
        return Ok(Some(rest.to_owned()));
    }
    Ok(None)
}

fn parse_args(raw: &[String]) -> Result<CliArgs, RustGenError> {
    let (mut rocq_folder, mut check_only, mut lemmas_only) = (None, false, false);
    let (mut files_dir, mut manifest_mode) = (None, ManifestMode::Workspace);
    let (mut sweep_path, mut sweep_rev, mut root, mut library) = (None, None, None, None);
    let mut idx = 0usize;
    while idx < raw.len() {
        let arg = &raw[idx];
        if arg == "--check" {
            check_only = true;
        } else if arg == "--lemmas-only" {
            lemmas_only = true;
        } else if arg == "--manifest=standalone" {
            manifest_mode = ManifestMode::Standalone;
        } else if let Some(v) = take_opt(raw, &mut idx, arg, "--files")? {
            files_dir = Some(PathBuf::from(v));
        } else if let Some(v) = take_opt(raw, &mut idx, arg, "--sweep-path")? {
            sweep_path = Some(v);
        } else if let Some(v) = take_opt(raw, &mut idx, arg, "--sweep-rev")? {
            validate_hex40(&v)?;
            sweep_rev = Some(v);
        } else if let Some(v) = take_opt(raw, &mut idx, arg, "--root")? {
            root = Some(PathBuf::from(v));
        } else if let Some(v) = take_opt(raw, &mut idx, arg, "--library")? {
            library = Some(PathBuf::from(v));
        } else if arg.starts_with("--") {
            return Err(RustGenError::new(format!("unknown flag `{arg}`")));
        } else if rocq_folder.is_none() {
            rocq_folder = Some(PathBuf::from(arg));
        } else {
            return Err(RustGenError::new(format!("unexpected argument `{arg}`")));
        }
        idx += 1;
    }
    if sweep_path.is_some() && sweep_rev.is_some() {
        return Err(RustGenError::new(
            "--sweep-path and --sweep-rev cannot be combined",
        ));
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
            "usage: rust_gen [--check] [--lemmas-only] [--files=DIR] [--manifest=standalone] [--sweep-path DIR] [--sweep-rev REV] [--root DIR] [--library DIR] <folder>/rocq",
        )
    })?;
    Ok(CliArgs {
        rocq_folder,
        check_only,
        lemmas_only,
        files_dir,
        manifest_mode,
        sweep_path,
        sweep_rev,
        root,
        library,
    })
}

fn validate_hex40(rev: &str) -> Result<(), RustGenError> {
    if rev.len() == 40
        && rev
            .bytes()
            .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
    {
        Ok(())
    } else {
        Err(RustGenError::new(format!(
            "--sweep-rev `{rev}` must be a 40-character lowercase hex commit SHA"
        )))
    }
}

fn resolve_sweep_dep(args: &CliArgs, is_cluster: bool) -> Result<SweepDep, RustGenError> {
    if !is_cluster {
        if args.sweep_path.is_some() || args.sweep_rev.is_some() {
            return Err(RustGenError::new(
                "--sweep-path and --sweep-rev apply only to cluster specifications",
            ));
        }
        return Ok(SweepDep::None);
    }
    if let Some(p) = &args.sweep_path {
        return Ok(SweepDep::Path(p.clone()));
    }
    if let Some(r) = &args.sweep_rev {
        return Ok(SweepDep::Git { rev: r.clone() });
    }
    match args.manifest_mode {
        ManifestMode::Workspace => Ok(SweepDep::Workspace),
        ManifestMode::Standalone => {
            if let Some(lib_dir) = &args.library {
                if let Some(ul_root) = lib_dir.parent().and_then(Path::parent) {
                    let remote = Command::new("git")
                        .args(["remote", "get-url", "origin"])
                        .current_dir(ul_root)
                        .output();
                    let is_ultrastate = remote.is_ok_and(|o| {
                        o.status.success()
                            && String::from_utf8_lossy(&o.stdout)
                                .contains("ultragraphdb/ultrastate")
                    });
                    if is_ultrastate {
                        let out = Command::new("git")
                            .args(["rev-parse", "HEAD"])
                            .current_dir(ul_root)
                            .output()
                            .map_err(|e| {
                                RustGenError::new(format!(
                                    "failed to resolve UltraState git HEAD for --sweep-rev: {e}"
                                ))
                            })?;
                        if out.status.success() {
                            let rev = String::from_utf8_lossy(&out.stdout).trim().to_owned();
                            validate_hex40(&rev)?;
                            return Ok(SweepDep::Git { rev });
                        }
                    }
                }
            }
            Err(RustGenError::new(
                "standalone cluster crate requires --sweep-path <dir> or --sweep-rev <40-hex> (cannot verify UltraState commit from --root)",
            ))
        }
    }
}

struct LoadedSpec {
    core_list: CoreList,
    is_cluster: bool,
    spec: ultrastate_rust::PrintedSpec,
    cluster: Option<ultrastate_rust::PrintedCluster>,
    shape: CoreShape,
    domains: CoreDomains,
    expected_reads: std::collections::BTreeMap<String, std::collections::BTreeSet<String>>,
    schema: Option<ClusterSchema>,
}

fn load_spec(args: &CliArgs) -> Result<LoadedSpec, RustGenError> {
    let core_txt_path = args.rocq_folder.join("core.txt");
    let core_text = std::fs::read_to_string(&core_txt_path)
        .map_err(|e| RustGenError::at(core_txt_path.display().to_string(), e.to_string()))?;
    let core_list = CoreList::parse(&core_text)?;
    let tool = RocqTool::find(
        &args.rocq_folder,
        args.root.as_deref(),
        args.library.as_deref(),
    )?;
    let is_cluster = core_list.cluster().cluster_name().is_some()
        || core_list.cluster().search_mode() == Some(SearchMode::Covering);
    let (spec, cluster) = if is_cluster {
        RocqReader::new(tool).read_with_cluster(&args.rocq_folder, &core_list)?
    } else {
        (
            RocqReader::new(tool).read_spec(&args.rocq_folder, &core_list)?,
            None,
        )
    };
    let shape = CoreShape::validate(&spec)?;
    let domains = CoreDomains::analyze(&spec, &shape, &core_list)?;
    let expected_reads = rocq_arm_reads(&spec, &shape)?;
    let schema = match &cluster {
        Some(cl) => Some(ClusterSchema::analyze(
            &spec, cl, &shape, &domains, &core_list,
        )?),
        None => None,
    };
    Ok(LoadedSpec {
        core_list,
        is_cluster,
        spec,
        cluster,
        shape,
        domains,
        expected_reads,
        schema,
    })
}

fn emit_crate_with_bin(
    args: &CliArgs,
    loaded: &LoadedSpec,
) -> Result<
    (
        ultrastate_rust::EmittedCrate,
        Vec<ultrastate_rust::ArmCasePlan>,
    ),
    RustGenError,
> {
    let sweep_dep = resolve_sweep_dep(args, loaded.is_cluster)?;
    let mut emitted = emit_rust_crate_with_sweep(
        &loaded.spec,
        &loaded.shape,
        &loaded.domains,
        &loaded.core_list,
        args.manifest_mode,
        &sweep_dep,
    )?;
    verify_reads(&emitted, &loaded.domains, &loaded.expected_reads)?;
    let plans = if let (Some(cl), Some(sch)) = (&loaded.cluster, &loaded.schema) {
        let (bin_files, plans) = emit_cluster_check_bin(
            loaded.core_list.crate_name(),
            &loaded.spec,
            cl,
            &loaded.shape,
            &loaded.domains,
            sch,
            &loaded.core_list,
            &loaded.expected_reads,
            DEFAULT_ARM_BUDGET,
        )?;
        for (rel, text) in bin_files {
            emitted.insert_file(rel, text);
        }
        plans
    } else {
        let (check_rs, plans) = emit_check_rs(
            loaded.core_list.crate_name(),
            &loaded.spec,
            &loaded.shape,
            &loaded.domains,
            &loaded.expected_reads,
            DEFAULT_ARM_BUDGET,
        )?;
        emitted.insert_file("src/bin/check.rs".to_owned(), check_rs);
        plans
    };
    Ok((emitted, plans))
}

fn run(args: &CliArgs) -> Result<(), RustGenError> {
    let loaded = load_spec(args)?;
    if args.lemmas_only {
        let dir = args
            .files_dir
            .as_deref()
            .ok_or_else(|| RustGenError::new("--lemmas-only requires --files=DIR"))?;
        let plans = plan_arm_cases(
            &loaded.shape,
            &loaded.domains,
            &loaded.expected_reads,
            DEFAULT_ARM_BUDGET,
        )?;
        return sync_dir_artifacts(
            dir,
            &loaded.spec,
            loaded.cluster.as_ref(),
            &loaded.shape,
            &loaded.domains,
            loaded.schema.as_ref(),
            &loaded.core_list,
            &loaded.expected_reads,
            &plans,
            false,
        );
    }
    let (emitted, plans) = emit_crate_with_bin(args, &loaded)?;
    let prepared_dir = if let Some(dir) = &args.files_dir {
        Some((
            dir,
            prepare_dir_artifacts(
                &loaded.spec,
                loaded.cluster.as_ref(),
                &loaded.shape,
                &loaded.domains,
                loaded.schema.as_ref(),
                &loaded.core_list,
                &loaded.expected_reads,
                &plans,
            )?,
        ))
    } else {
        None
    };
    let out_dir = resolve_out_dir(&args.rocq_folder, loaded.core_list.crate_name());
    if args.check_only {
        check_on_disk(&out_dir, emitted.files(), loaded.is_cluster)?;
    } else {
        write_to_disk(&out_dir, emitted.files(), loaded.is_cluster)?;
    }
    if let Some((dir, artifacts)) = prepared_dir {
        apply_dir_artifacts(dir, &artifacts, args.check_only)?;
    }
    Ok(())
}

struct DirArtifacts {
    lemmas: std::collections::BTreeMap<String, String>,
    text_v: Option<String>,
    covering: Option<ultrastate_rust::CoveringFiles>,
}

#[expect(
    clippy::too_many_arguments,
    reason = "builds core lemmas, optional Text.v, and optional covering lemmas before touching disk"
)]
fn prepare_dir_artifacts(
    spec: &ultrastate_rust::PrintedSpec,
    cluster: Option<&ultrastate_rust::PrintedCluster>,
    shape: &CoreShape,
    domains: &CoreDomains,
    schema: Option<&ClusterSchema>,
    core_list: &CoreList,
    expected_reads: &std::collections::BTreeMap<String, std::collections::BTreeSet<String>>,
    plans: &[ultrastate_rust::ArmCasePlan],
) -> Result<DirArtifacts, RustGenError> {
    let lemmas = emit_lemmas(spec, shape, domains, expected_reads, plans)?;
    let (text_v, covering) = if let (Some(cl), Some(sch)) = (cluster, schema) {
        let tv = emit_text_v(spec, cl, shape, domains, sch, core_list)?;
        let cov = if core_list.cluster().search_mode() == Some(SearchMode::Covering) {
            Some(emit_covering(spec, cl, shape, domains, sch, core_list)?)
        } else {
            None
        };
        (Some(tv), cov)
    } else {
        (None, None)
    };
    Ok(DirArtifacts {
        lemmas,
        text_v,
        covering,
    })
}

fn apply_dir_artifacts(
    dir: &Path,
    artifacts: &DirArtifacts,
    check_only: bool,
) -> Result<(), RustGenError> {
    if check_only {
        check_lemmas_on_disk(dir, &artifacts.lemmas)?;
        if let Some(tv) = &artifacts.text_v {
            check_text_on_disk(dir, tv)?;
        }
        if let Some(cov) = &artifacts.covering {
            check_covering_on_disk(dir, cov)?;
        }
    } else {
        write_lemmas_to_dir(dir, &artifacts.lemmas)?;
        if let Some(tv) = &artifacts.text_v {
            write_text_to_dir(dir, tv)?;
        }
        if let Some(cov) = &artifacts.covering {
            write_covering_to_dir(dir, cov)?;
        }
    }
    Ok(())
}

#[expect(
    clippy::too_many_arguments,
    reason = "writes or checks core lemmas, optional Text.v, and optional covering lemmas under --files dir"
)]
fn sync_dir_artifacts(
    dir: &Path,
    spec: &ultrastate_rust::PrintedSpec,
    cluster: Option<&ultrastate_rust::PrintedCluster>,
    shape: &CoreShape,
    domains: &CoreDomains,
    schema: Option<&ClusterSchema>,
    core_list: &CoreList,
    expected_reads: &std::collections::BTreeMap<String, std::collections::BTreeSet<String>>,
    plans: &[ultrastate_rust::ArmCasePlan],
    check_only: bool,
) -> Result<(), RustGenError> {
    let artifacts = prepare_dir_artifacts(
        spec,
        cluster,
        shape,
        domains,
        schema,
        core_list,
        expected_reads,
        plans,
    )?;
    apply_dir_artifacts(dir, &artifacts, check_only)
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
    is_cluster: bool,
) -> Result<(), RustGenError> {
    if is_cluster && out_dir.join("src/bin/check.rs").exists() {
        return Err(RustGenError::at(
            out_dir.join("src/bin/check.rs").display().to_string(),
            "stale `src/bin/check.rs` exists beside cluster `src/bin/check/main.rs` (--check)",
        ));
    }
    if !is_cluster && out_dir.join("src/bin/check/main.rs").exists() {
        return Err(RustGenError::at(
            out_dir.join("src/bin/check/main.rs").display().to_string(),
            "stale `src/bin/check/main.rs` exists beside single-machine `src/bin/check.rs` (--check)",
        ));
    }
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
    is_cluster: bool,
) -> Result<(), RustGenError> {
    if is_cluster {
        let stale = out_dir.join("src/bin/check.rs");
        if stale.exists() {
            std::fs::remove_file(&stale)
                .map_err(|e| RustGenError::at(stale.display().to_string(), e.to_string()))?;
        }
    } else {
        let stale_dir = out_dir.join("src/bin/check");
        if stale_dir.exists() {
            std::fs::remove_dir_all(&stale_dir)
                .map_err(|e| RustGenError::at(stale_dir.display().to_string(), e.to_string()))?;
        }
    }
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
    fn test_parse_sweep_flags() {
        let p1: Vec<String> = ["--sweep-path", "../sweep", "a/rocq"]
            .map(str::to_owned)
            .to_vec();
        assert_eq!(
            parse_args(&p1).unwrap().sweep_path.as_deref(),
            Some("../sweep")
        );
        let rev = "0123456789abcdef0123456789abcdef01234567";
        let p2: Vec<String> = [format!("--sweep-rev={rev}"), "a/rocq".to_owned()].to_vec();
        assert_eq!(parse_args(&p2).unwrap().sweep_rev.as_deref(), Some(rev));
        let both: Vec<String> = ["--sweep-path=../s", &format!("--sweep-rev={rev}"), "a/rocq"]
            .map(str::to_owned)
            .to_vec();
        assert!(parse_args(&both)
            .unwrap_err()
            .to_string()
            .contains("cannot be combined"));
        let bad_rev: Vec<String> = ["--sweep-rev", "NOT_HEX", "a/rocq"]
            .map(str::to_owned)
            .to_vec();
        assert!(parse_args(&bad_rev)
            .unwrap_err()
            .to_string()
            .contains("40-character lowercase hex"));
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
