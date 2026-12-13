// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::path::PathBuf;

use tla_tools_resolve::RootName;
use ultrastate_tla::{ModelConstant, TlaModel};

use crate::utils::files::write;
use crate::utils::git::git;
use crate::utils::rustfmt::rustfmt;
use crate::{CrateWriter, GenCommand, GenError, GenReport, Generator, Provenance};

impl GenCommand {
    /// Generates: loads the model, prints the crate, and writes it.
    ///
    /// # Errors
    /// Any [`GenError`]: a wrong command line, a model that does not load, a construct the
    /// printer refuses, a foreign file in the crate's `src/`, or a failed write.
    pub fn run(&self) -> Result<GenReport, GenError> {
        let is_crate = self.out().is_dir();
        if self.is_multiple() && !is_crate {
            return Err(GenError::Usage(
                "--multiple_out_files writes a crate: name an existing folder to hold it"
                    .to_owned(),
            ));
        }
        let writer = if is_crate {
            let name = self.crate_name().ok_or_else(|| {
                GenError::Usage(
                    "--folder_out_name=<name>: the folder and name of the crate".to_owned(),
                )
            })?;
            let writer = CrateWriter::new(&self.out().join(name));
            writer.check_sources()?;
            Some((writer, name))
        } else {
            None
        };
        let spec_dir = std::fs::canonicalize(self.spec_dir())
            .map_err(|error| GenError::io(self.spec_dir(), &error))?;
        let top = PathBuf::from(git(&spec_dir, &["rev-parse", "--show-toplevel"]));
        let model = TlaModel::load(self.config())?;
        let generated = Generator::new(&model, self.is_multiple()).generate()?;
        let source_file = format!("{}.tla", generated.source_module());
        let provenance = Provenance::collect(
            &spec_dir,
            &source_file,
            &model_line(&model),
            &self.command_line(&top),
        );
        let storage = (
            generated.int_type().to_owned(),
            generated.set_type().to_owned(),
        );
        if let Some((writer, name)) = writer {
            let report = writer.write(&generated.crate_files(name), &provenance)?;
            return Ok(GenReport::new(writer.dir(), storage, Some(report)));
        }
        write(self.out(), &(provenance.header() + &generated.core_file()))?;
        rustfmt(self.out())?;
        Ok(GenReport::new(self.out(), storage, None))
    }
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
