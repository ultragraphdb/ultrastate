// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::path::{Path, PathBuf};

use tla_tools_resolve::RootName;
use ultrastate_tla::{ModelConstant, ModelSizes, ObligationSettings, Obligations, TlaModel};

use super::USAGE;
use crate::utils::default_paths::write_default_paths;
use crate::utils::git::git;
use crate::utils::modules::module_files;
use crate::{
    CheckCrate, CrateManifest, CrateSettings, CrateWriter, GenCommand, GenError, GenReport,
    GeneratedCrate, GeneratedFile, Generator, Provenance,
};

impl GenCommand {
    /// Generates: writes the default `config.path` beside the spec folder unless the out folder
    /// has one at or above it, loads the model, prints the crate, checks the model's obligations within the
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
        let config = canonical(self.config())?;
        let models = config.parent().unwrap_or(&spec_dir);
        let paths = write_default_paths(&spec_dir, models, &canonical(self.out())?)?;
        let (manifest, stated) = self.manifest(&spec_dir)?;
        let model = TlaModel::load(self.config())?;
        let sizes = self.model_sizes(&config, &model)?;
        let resized = match &sizes {
            Some(sizes) => Some(model.with_sizes(sizes)?),
            None => None,
        };
        let printed = resized.as_ref().unwrap_or(&model);
        let generated = Generator::new(printed, self.is_multiple())
            .with_storage(self.storage())
            .with_in_place(self.steps_in_place())
            .generate()?
            .with_manifest(manifest.clone());
        let source = canonical(generated.source_file())?;
        if !source.starts_with(&spec_dir) {
            return Err(GenError::Usage(format!(
                "{} does not hold {}, the module that defines Step\n{USAGE}",
                self.spec_dir().display(),
                source.display()
            )));
        }
        if !self.skips_obligations() {
            let settings = ObligationSettings::new().with_budget(self.obligation_budget());
            let _report = Obligations::new(&model, settings)?.check()?;
        }
        let mut inputs = self.inputs(config, &model)?;
        inputs.extend(stated);
        let provenance = self
            .provenance((&spec_dir, &source), &inputs, &model)?
            .with_sizes(resized.as_ref().map(model_line).as_deref());
        let storage = (
            generated.int_type().to_owned(),
            generated.set_type().to_owned(),
        );
        let check = match check_writer {
            Some(to) => Some((self.check_files(&generated, &model)?, to)),
            None => None,
        };
        let writer = writer.with_edition(manifest.edition());
        let report = writer.write(&generated.crate_files(self.crate_name()), &provenance)?;
        let mut gen_report = GenReport::new(writer.dir(), storage, report).with_paths(paths);
        if let Some((files, to)) = check {
            gen_report = gen_report.with_check(
                to.with_edition(manifest.edition())
                    .write(&files, &provenance)?,
            );
        }
        Ok(gen_report)
    }

    /// How the crates' manifests state what a workspace can give them, and the file that says so, if
    /// one does. A core printed at the model's own sizes for its check crate is a copy of the one
    /// that is shipped, so it is not published.
    fn manifest(&self, spec: &Path) -> Result<(CrateManifest, Option<PathBuf>), GenError> {
        if !self.stands_alone() {
            return Ok((CrateManifest::Workspace, None));
        }
        let file = CrateSettings::file_of(spec)?;
        let manifest = CrateManifest::Standalone(CrateSettings::read(&file)?);
        let is_copy = self.writes_check_crate() && self.sizes().is_some();
        let manifest = if is_copy {
            manifest.unpublished()
        } else {
            manifest
        };
        Ok((manifest, Some(file)))
    }

    /// The provenance of the run's crates: `model`, read with the files `inputs`, whose module
    /// `source` in the folder `spec_dir` defines `Step`.
    fn provenance(
        &self,
        (spec_dir, source): (&Path, &Path),
        inputs: &[PathBuf],
        model: &TlaModel,
    ) -> Result<Provenance, GenError> {
        let top = PathBuf::from(git(spec_dir, &["rev-parse", "--show-toplevel"]));
        let (model, command) = (model_line(model), self.command_line(&top));
        let provenance = Provenance::collect(spec_dir, source, inputs, &model, &command)?;
        Ok(provenance
            .with_obligations(!self.skips_obligations())
            .with_budget(self.obligation_budget()))
    }

    /// The files the run reads but `crate.toml`: the model's configuration `config`, the sizes' file, and every module.
    fn inputs(&self, config: PathBuf, model: &TlaModel) -> Result<Vec<PathBuf>, GenError> {
        let mut inputs = vec![config];
        if let Some(sizes) = self.sizes() {
            let file = canonical(sizes)?;
            if !inputs.contains(&file) {
                inputs.push(file);
            }
        }
        for file in module_files(model) {
            inputs.push(canonical(&file)?);
        }
        Ok(inputs)
    }

    /// The sizes the run prints the crate for: those of the file `--sizes` names, or the model's own
    /// when it names the model's configuration `config`.
    ///
    /// # Errors
    /// [`GenError::Load`] when the file does not give sizes, and [`GenError::Usage`] when the run
    /// writes a check crate at other sizes than the model's, which `tla-rs` explores.
    fn model_sizes(&self, config: &Path, model: &TlaModel) -> Result<Option<ModelSizes>, GenError> {
        let Some(path) = self.sizes() else {
            return Ok(None);
        };
        let own = model.own_sizes();
        if canonical(path)? == config {
            return Ok(Some(own));
        }
        let sizes = ModelSizes::read(path)?;
        if self.writes_check_crate() && sizes.values() != own.values() {
            return Err(GenError::Usage(format!(
                "--check_crate at the sizes of {}, which are not the model's: tla-rs explores the \
                 model, so its core takes --sizes={}",
                path.display(),
                self.config().display()
            )));
        }
        Ok(Some(sizes))
    }

    /// The files of the check crate of `generated`, generated from `model`. Its oracle loads
    /// the run's configuration, by file name.
    ///
    /// # Errors
    /// [`GenError::Unsupported`] when `generated` holds no cluster.
    fn check_files(
        &self,
        generated: &GeneratedCrate,
        model: &TlaModel,
    ) -> Result<Vec<GeneratedFile>, GenError> {
        let config = self.config().file_name().unwrap_or_default();
        let config = config.to_string_lossy();
        let check = CheckCrate::new(generated, model, self.crate_name(), &config)?;
        Ok(check.with_budget(self.obligation_budget()).files())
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
