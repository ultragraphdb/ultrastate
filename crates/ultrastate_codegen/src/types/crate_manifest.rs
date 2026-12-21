// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use crate::CrateSettings;
use crate::utils::texts::EDITION;

/// Where UltraState's crates come from outside its workspace.
const REPOSITORY: &str = "https://github.com/ultragraphdb/ultrastate";

/// How the manifests of the generated crates state what a workspace can give them.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum CrateManifest {
    /// They inherit the package's keys, UltraState's crates and the lints from UltraState's
    /// workspace.
    #[default]
    Workspace,
    /// They inherit nothing: the package's keys are the settings', UltraState's crates come from its
    /// repository, and the crates state no lints.
    Standalone(CrateSettings),
}

impl CrateManifest {
    /// The edition of the crates.
    #[must_use]
    pub fn edition(&self) -> &str {
        match self {
            Self::Workspace => EDITION,
            Self::Standalone(settings) => settings.edition(),
        }
    }

    /// The lines of `[package]` after the crate's name and description.
    pub(crate) fn package(&self) -> String {
        match self {
            Self::Workspace => "edition.workspace = true\nrust-version.workspace = \
                                true\nversion.workspace = true\nlicense = \
                                \"Apache-2.0\"\npublish = false\n"
                .to_owned(),
            Self::Standalone(settings) => settings.lines(),
        }
    }

    /// The line of `[dependencies]` for UltraState's crate `name`.
    pub(crate) fn dependency(&self, name: &str) -> String {
        match self {
            Self::Workspace => format!("{name}.workspace = true\n"),
            Self::Standalone(_) => {
                format!("{name} = {{ git = \"{REPOSITORY}\", branch = \"main\" }}\n")
            }
        }
    }

    /// The section `[lints]`, after a blank line; empty without one.
    pub(crate) fn lints(&self) -> &'static str {
        match self {
            Self::Workspace => "\n[lints]\nworkspace = true\n",
            Self::Standalone(_) => "",
        }
    }

    /// This manifest, of a crate that is not published.
    pub(crate) fn unpublished(self) -> Self {
        match self {
            Self::Workspace => Self::Workspace,
            Self::Standalone(settings) => Self::Standalone(settings.unpublished()),
        }
    }
}
