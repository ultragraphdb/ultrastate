// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use crate::Provenance;
use crate::utils::texts::{GENERATED_MARK, LICENSE, TLA_RS_COMMIT};

impl Provenance {
    /// The header as `//` comment lines, with the blank line after it.
    #[must_use]
    pub fn header(&self) -> String {
        let obligations = if self.checked {
            "checked"
        } else {
            "not checked"
        };
        let sizes = (self.sizes.as_ref())
            .map_or_else(String::new, |sizes| format!("// Sizes:      {sizes}\n"));
        format!(
            "// {GENERATED_MARK}: changes are lost when the file is generated again.\n\
             //\n\
             // Generated:  {}\n\
             // Generator:  {} {} (gen)\n\
             // Parser:     tla-rs {TLA_RS_COMMIT}\n\
             // Source:     {}\n\
             // Inputs:     sha256 {}\n\
             // Commit:     {} (for information)\n\
             // Model:      {}\n{sizes}\
             // Obligations: {obligations}, budget {}\n\
             // Command:    {}\n\n",
            self.generated,
            env!("CARGO_PKG_NAME"),
            env!("CARGO_PKG_VERSION"),
            self.source,
            self.inputs,
            self.commit,
            self.model,
            self.budget,
            self.command,
        )
    }

    /// The header of a Rust source file of a crate: the license, then [`Provenance::header`].
    #[must_use]
    pub fn rust_header(&self) -> String {
        format!("{LICENSE}//\n{}", self.header())
    }

    /// The header of a TOML file: [`Provenance::header`] with `#` comments.
    #[must_use]
    pub fn toml_header(&self) -> String {
        self.header().replace("// ", "# ").replace("//", "#")
    }
}
