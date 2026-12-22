// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! `Exec.v`: `Init`, `Next` and the properties once more, computed over states whose sets are
//! lists, and the proofs that they are the specification's.

mod decided;
mod equality;
mod proofs;
mod single;
mod states;

use crate::RocqError;
use crate::types::printer::Printer;
use crate::types::spec_file::LICENCE;
use crate::types::translation::Translation;

const IMPORTS: &str = "\
From Stdlib Require Import ZArith Lia List Bool.
From UltraState Require Import Ranges Majority Update Finite Cluster.
From Proof Require Import Spec.
Import ListNotations.
Open Scope Z_scope.

Section Exec.
Context {C : Constants}.
";

/// The text of `Exec.v` for `translation`.
pub(crate) fn text(translation: &Translation) -> Result<String, RocqError> {
    let printer = Printer::of_lists(&translation.schema, &translation.types());
    let out = [
        LICENCE.to_owned() + IMPORTS,
        equality::text(translation, &printer),
        states::text(translation, &printer),
        match &translation.cluster {
            Some(cluster) => proofs::text(translation, cluster),
            None => single::PROOFS.to_owned(),
        },
        decided::text(translation, &printer),
        "End Exec.\n".to_owned(),
    ];
    printer.finish()?;
    Ok(out.join("\n"))
}
