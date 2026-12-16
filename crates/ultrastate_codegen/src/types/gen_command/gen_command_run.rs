// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::path::{Path, PathBuf};

use tla_tools_resolve::RootName;
use ultrastate_tla::{ModelConstant, ObligationSettings, Obligations, TlaModel};

use super::USAGE;
use crate::utils::files::relative;
use crate::utils::git::git;
use crate::utils::modules::module_files;
use crate::{
    CheckCrate, CrateWriter, GenCommand, GenError, GenReport, GeneratedCrate, GeneratedFile,
    Generator, Provenance,
};

impl GenCommand {
    /// Generates: loads the model, prints the crate, checks the model's obligations within the
    /// run's budget unless the run skips them, and writes the crate to `<out>/<name>` and, with
    /// `--check_crate`, the check crate to `<out>/<name>_check`, both with the same headers. The generated code's
    /// fallbacks are unreachable only where the obligations hold.
    ///
    /// # Errors
    /// Any [`GenError`]: an out path that is not a folder, a spec folder that does not hold the
    /// module defining `Step`, a model that does not load, a construct the printer refuses, an
    /// obligation that fails ([`GenError::Obligations`]), a check crate of a model without a
    /// cluster, a foreign file in either crate, or a failed write.
    pub fn run(&self) -> Result<GenReport, GenError> {
        if !self.out().is_dir() {
            return Err(GenError::Usage(format!(
                "{} is not a folder: gen writes the crate <out>/<name> into an existing folder\n{USAGE}",
                self.out().display()
            )));
        }
        let writer = CrateWriter::new(&self.out().join(self.crate_name()));
        writer.check_sources()?;
        let check_writer = self
            .writes_check_crate()
            .then(|| CrateWriter::new(&self.out().join(format!("{}_check", self.crate_name()))));
        if let Some(check_writer) = &check_writer {
            check_writer.check_sources()?;
        }
        let spec_dir = canonical(self.spec_dir())?;
        let model = TlaModel::load(self.config())?;
        let generated = Generator::new(&model, self.is_multiple()).generate()?;
        let source = canonical(generated.source_file())?;
        if !source.starts_with(&spec_dir) {
            return Err(GenError::Usage(format!(
                "{} does not hold {}, the module that defines Step\n{USAGE}",
                self.spec_dir().display(),
                source.display()
            )));
        }
        let checked = !self.skips_obligations();
        let evaluations = if checked {
            let settings = ObligationSettings::new().with_budget(self.obligation_budget());
            Obligations::new(&model, settings)?.check()?.evaluations()
        } else {
            0
        };
        let mut inputs = vec![canonical(self.config())?];
        for file in module_files(&model) {
            inputs.push(canonical(&file)?);
        }
        let top = PathBuf::from(git(&spec_dir, &["rev-parse", "--show-toplevel"]));
        let provenance = Provenance::collect(
            &spec_dir,
            &source,
            &inputs,
            &model_line(&model),
            &self.command_line(&top),
        )?
        .with_obligations(checked)
        .with_budget(self.obligation_budget());
        let storage = (
            generated.int_type().to_owned(),
            generated.set_type().to_owned(),
        );
        let check = match check_writer {
            Some(to) => Some((self.check_files(&generated, &model, &to, evaluations)?, to)),
            None => None,
        };
        let report = writer.write(&generated.crate_files(self.crate_name()), &provenance)?;
        let mut gen_report = GenReport::new(writer.dir(), storage, report);
        if let Some(((files, config), to)) = check {
            gen_report = gen_report.with_check(to.write(&files, &provenance)?, &config);
        }
        Ok(gen_report)
    }

    /// The files of the check crate of `generated`, generated from `model` after an obligations'
    /// check of `evaluations` evaluations, which `writer` writes, and the run's configuration, which its oracle loads, as a path from the check
    /// crate's folder.
    ///
    /// # Errors
    /// [`GenError::Unsupported`] when `generated` holds no cluster; [`GenError::Io`] when the
    /// out folder or the configuration cannot be resolved.
    fn check_files(
        &self,
        generated: &GeneratedCrate,
        model: &TlaModel,
        writer: &CrateWriter,
        evaluations: u64,
    ) -> Result<(Vec<GeneratedFile>, PathBuf), GenError> {
        let dir = canonical(self.out())?.join(writer.dir().file_name().unwrap_or_default());
        let config = relative(&dir, &canonical(self.config())?);
        let check = CheckCrate::new(generated, model, self.crate_name(), &config)?;
        let files = check
            .with_budget(self.obligation_budget())
            .with_evaluations(evaluations)
            .files();
        Ok((files, PathBuf::from(config)))
    }
}

/// `path` as an absolute path without links.
fn canonical(path: &Path) -> Result<PathBuf, GenError> {
    std::fs::canonicalize(path).map_err(|error| GenError::io(path, &error))
}

/// The model's constants of the root module, as the header's `Model:` line gives them.
fn model_line(model: &TlaModel) -> String {
    let spec = model.module().spec();
    model
        .constants()
        .iter()
        .filter(|c| matches!(spec.lookup(c.name()), Some(RootName::Const(_))))
        .map(ModelConstant::to_string)
        .collect::<Vec<_>>()
        .join(", ")
}
