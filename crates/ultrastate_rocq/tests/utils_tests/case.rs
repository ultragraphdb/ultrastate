// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::path::{Path, PathBuf};

use ultrastate_rocq::{RocqError, Translation};

/// The constants that the cases give the fixture `Cell.tla`.
const CELL_CONFIG: &str = "CONSTANTS\n  N = 3\n  Max = 2\n  Buggy = FALSE\n";

/// The fixture file `file`.
pub fn fixture(file: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(file)
}

/// A specification to translate: a fixture module with lines changed and definitions added,
/// the properties that `proof.txt` names, and a configuration.
pub struct Case {
    name: String,
    module: String,
    text: String,
    properties: Vec<String>,
    config: String,
    proof: Option<String>,
    spec: Vec<(String, String)>,
}

impl Case {
    /// The cluster of `Cell.tla`, under the name `name`, which no other case has.
    pub fn cell(name: &str) -> Self {
        Self::of(name, "Cell").config(CELL_CONFIG)
    }

    /// The fixture module `module`, under the name `name`.
    pub fn of(name: &str, module: &str) -> Self {
        let text = std::fs::read_to_string(fixture(&format!("{module}.tla"))).unwrap();
        Self {
            name: name.to_owned(),
            module: module.to_owned(),
            text,
            properties: Vec::new(),
            config: String::new(),
            proof: None,
            spec: Vec::new(),
        }
    }

    /// The module with the one occurrence of `from` replaced by `to`.
    pub fn with(mut self, from: &str, to: &str) -> Self {
        assert_eq!(
            self.text.matches(from).count(),
            1,
            "{from:?} once in {}",
            self.module
        );
        self.text = self.text.replacen(from, to, 1);
        self
    }

    /// The module with `text` added before its end.
    pub fn adding(mut self, text: &str) -> Self {
        let end = self.text.rfind("\n====").unwrap();
        self.text.insert_str(end, &format!("\n{text}"));
        self
    }

    /// The case with the property `name` in `proof.txt`.
    pub fn property(mut self, name: &str) -> Self {
        self.properties.push(name.to_owned());
        self
    }

    /// The case with the configuration `text`.
    pub fn config(mut self, text: &str) -> Self {
        self.config = text.to_owned();
        self
    }

    /// The case with `text` as all of `proof.txt`.
    pub fn proof(mut self, text: &str) -> Self {
        self.proof = Some(text.to_owned());
        self
    }

    /// The case with the module `module` beside it in `spec/`, of the fixture file of that name.
    pub fn beside(mut self, module: &str) -> Self {
        let text = std::fs::read_to_string(fixture(&format!("{module}.tla"))).unwrap();
        self.spec.push((module.to_owned(), text));
        self
    }

    /// The line of the module that holds `text` first.
    pub fn line_of(&self, text: &str) -> usize {
        let found = self.text.lines().position(|line| line.contains(text));
        found.unwrap_or_else(|| panic!("{text:?} in no line")) + 1
    }

    /// The folder `rocq` of the case, written anew.
    pub fn folder(&self) -> PathBuf {
        let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
            .join("rocq_cases")
            .join(&self.name);
        let _gone = std::fs::remove_dir_all(&root);
        let rocq = root.join("rocq");
        std::fs::create_dir_all(&rocq).unwrap();
        std::fs::create_dir_all(root.join("spec")).unwrap();
        for (module, text) in &self.spec {
            std::fs::write(root.join("spec").join(format!("{module}.tla")), text).unwrap();
        }
        std::fs::write(rocq.join(format!("{}.tla", self.module)), &self.text).unwrap();
        std::fs::write(rocq.join("Case.cfg"), &self.config).unwrap();
        let properties: String = self
            .properties
            .iter()
            .map(|name| format!("property {name}\n"))
            .collect();
        let proof = self.proof.clone().unwrap_or_else(|| {
            format!(
                "module {}\ninvariant Holds\n{properties}configuration Case.cfg\n",
                self.module
            )
        });
        std::fs::write(rocq.join("proof.txt"), proof).unwrap();
        rocq
    }

    /// The translation of the case.
    pub fn read(&self) -> Result<Translation, RocqError> {
        Translation::read(&self.folder())
    }

    /// The texts of `Spec.v` and `Exec.v`. Where `ULTRASTATE_ROCQ_TEXTS` names a folder, they
    /// are written there too, in a folder of the case's name, for `rocq compile`.
    pub fn texts(&self) -> (String, String) {
        let translation = self
            .read()
            .unwrap_or_else(|error| panic!("{}: {error}", self.name));
        let spec = translation
            .spec()
            .unwrap_or_else(|error| panic!("{}: {error}", self.name));
        let exec = translation
            .exec()
            .unwrap_or_else(|error| panic!("{}: {error}", self.name));
        if let Some(texts) = std::env::var_os("ULTRASTATE_ROCQ_TEXTS") {
            let folder = Path::new(&texts).join(&self.name);
            std::fs::create_dir_all(&folder).unwrap();
            std::fs::write(folder.join("Spec.v"), &spec).unwrap();
            std::fs::write(folder.join("Exec.v"), &exec).unwrap();
        }
        (spec, exec)
    }

    /// The text of `Spec.v`, whether or not `Exec.v` has one.
    pub fn spec(&self) -> String {
        let translation = self
            .read()
            .unwrap_or_else(|error| panic!("{}: {error}", self.name));
        if translation.exec().is_ok() {
            return self.texts().0;
        }
        translation
            .spec()
            .unwrap_or_else(|error| panic!("{}: {error}", self.name))
    }

    /// The text of `Exec.v`.
    pub fn exec(&self) -> String {
        self.texts().1
    }

    /// The refusal of the case: by the reading, or by the text of `Spec.v` or of `Exec.v`.
    pub fn refusal(&self) -> RocqError {
        let translation = match self.read() {
            Ok(translation) => translation,
            Err(error) => return error,
        };
        let spec = translation.spec().err();
        let exec = translation.exec().err();
        spec.or(exec)
            .unwrap_or_else(|| panic!("{}: accepted", self.name))
    }

    /// The text of the refusal, and the line it stands at in the case's module.
    pub fn refused(&self) -> (String, usize) {
        let error = self.refusal();
        let location = error
            .location()
            .unwrap_or_else(|| panic!("{}: {error} has no place", self.name));
        assert_eq!(location.module(), self.module, "{error}");
        (error.what().to_owned(), location.line())
    }

    /// As [`Case::refused`], where the refusal must stand at the line that holds `text`.
    pub fn refused_at(&self, text: &str) -> String {
        let (what, line) = self.refused();
        assert_eq!(line, self.line_of(text), "{what}");
        what
    }
}

/// The definition `name` of `text`, from `Definition name` to the line that ends in a dot.
pub fn definition(text: &str, name: &str) -> String {
    let head = format!("Definition {name} ");
    let start = text
        .find(&head)
        .unwrap_or_else(|| panic!("no definition {name}"));
    let rest = &text[start..];
    let end = rest
        .find(".\n")
        .unwrap_or_else(|| panic!("no end of {name}"));
    rest[..=end].to_owned()
}

/// The definition `name` of a property in `Spec.v` of a case of `Cell.tla` with `added`.
pub fn cell_property(case: &str, added: &str, name: &str) -> String {
    let case = Case::cell(case).adding(added).property(name);
    definition(&case.spec(), name)
}

/// The definition `name` of a property in `Exec.v` of a case of `Cell.tla` with `added`.
pub fn cell_decided(case: &str, added: &str, name: &str) -> String {
    let case = Case::cell(case).adding(added).property(name);
    definition(&case.exec(), &format!("{name}X"))
}

/// The refusal of a case of `Cell.tla` with `added` and the property `name`, which must stand
/// at the line that holds `at`.
pub fn cell_refused(case: &str, added: &str, name: &str, at: &str) -> String {
    Case::cell(case).adding(added).property(name).refused_at(at)
}
