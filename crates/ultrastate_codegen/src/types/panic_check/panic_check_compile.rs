// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::path::{Path, PathBuf};
use std::process::Command;

use crate::{GenError, PanicCheck};

/// The flags of the release profile, with aborting panics.
const RELEASE: [&str; 14] = [
    "--edition",
    "2021",
    "-C",
    "opt-level=3",
    "-C",
    "codegen-units=1",
    "-C",
    "panic=abort",
    "-C",
    "debug-assertions=off",
    "-C",
    "overflow-checks=off",
    "--cap-lints",
    "allow",
];

impl PanicCheck {
    /// Compiles the crate and the probe; returns the crate's object and the probe's.
    pub(super) fn compile(
        &self,
        lib_rs: &Path,
        crate_name: &str,
        probe: &str,
    ) -> Result<[PathBuf; 2], GenError> {
        let dir = &std::path::absolute(&self.out_dir)
            .map_err(|error| GenError::io(&self.out_dir, &error))?;
        std::fs::create_dir_all(dir).map_err(|error| GenError::io(dir, &error))?;
        let lib_rs = &std::path::absolute(lib_rs).map_err(|error| GenError::io(lib_rs, &error))?;
        let suffix = self.target.as_deref().unwrap_or("host");
        let rlib = dir.join(format!("lib{crate_name}.rlib"));
        let object = dir.join(format!("{crate_name}-{suffix}.o"));
        let emit = format!("link={},obj={}", rlib.display(), object.display());
        self.rustc(
            dir,
            lib_rs,
            &[
                "--crate-type",
                "rlib",
                "--crate-name",
                crate_name,
                "--emit",
                &emit,
            ],
        )?;
        let probe_rs = dir.join(format!("{crate_name}_probe.rs"));
        std::fs::write(&probe_rs, probe).map_err(|error| GenError::io(&probe_rs, &error))?;
        let probe_object = dir.join(format!("{crate_name}_probe-{suffix}.o"));
        let extern_arg = format!("{crate_name}={}", rlib.display());
        let probe_emit = format!("obj={}", probe_object.display());
        let args = [
            "--crate-type",
            "lib",
            "--extern",
            &extern_arg,
            "--emit",
            &probe_emit,
        ];
        self.rustc(dir, &probe_rs, &args)?;
        Ok([object, probe_object])
    }

    /// Runs `rustc` in `dir` on `source` with the release flags, the target, and `args`. Its
    /// intermediate files go to `dir`, so checks writing to different folders do not share them.
    fn rustc(&self, dir: &Path, source: &Path, args: &[&str]) -> Result<(), GenError> {
        let mut rustc = Command::new("rustc");
        let _flags = rustc.current_dir(dir).args(RELEASE).args(args).arg(source);
        if let Some(target) = &self.target {
            let _target = rustc.args(["--target", target]);
        }
        let output = rustc
            .output()
            .map_err(|error| GenError::io(source, &error))?;
        if output.status.success() {
            Ok(())
        } else {
            Err(GenError::Io {
                path: source.to_path_buf(),
                message: format!(
                    "rustc does not compile it: {}",
                    String::from_utf8_lossy(&output.stderr).trim()
                ),
            })
        }
    }
}
