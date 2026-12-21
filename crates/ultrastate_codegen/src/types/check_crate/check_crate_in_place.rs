// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use super::CheckCrate;

/// The file of `both_steps`, by path below `src/`.
const BOTH_STEPS: (&str, &str) = (
    "utils/both_steps.rs",
    include_str!("../../../templates/check/both_steps.rs.in"),
);

/// What the texts of a check crate say when its core steps in place, in place of what they say
/// otherwise: wherever they call `step`, `both_steps` compares it with `step_in_place`.
const IN_PLACE: [(&str, &str); 12] = [
    (
        "use __CORE__::{step, Event, Node, NodeOut};",
        "use __CORE__::{Event, Node, NodeOut};",
    ),
    (
        "use __CORE__::{step, Event, Node};",
        "use __CORE__::{Event, Node};",
    ),
    (
        "pub(crate) mod core_files;",
        "pub(crate) mod both_steps;\npub(crate) mod core_files;",
    ),
    // `obligation_steps` and its worker.
    (
        "use crate::{Alpha, CheckError, Decode, StepReads};",
        "use crate::utils::both_steps::both_steps;\nuse crate::{Alpha, CheckError, Decode, StepReads};",
    ),
    (
        "let given = step(node, event);",
        "let given = both_steps(node, event).map_err(named)?;",
    ),
    (
        "use crate::{Alpha, Decode};\n",
        "use crate::utils::both_steps::both_steps;\nuse crate::{Alpha, Decode};\n",
    ),
    (
        "let given = step(known.node, event);",
        "let given = both_steps(known.node, event).ok()?;",
    ),
    // The arms whose calls the obligations abstract.
    (
        "use crate::utils::node_fields::{same_field, NODE_FIELDS};",
        "use crate::utils::both_steps::both_steps;\nuse crate::utils::node_fields::{same_field, \
         NODE_FIELDS};",
    ),
    (
        "let generated = step(node, *event);",
        "let generated = match both_steps(node, *event) {\n                Ok(generated) => \
         generated,\n                Err(failure) => return Some(failure),\n            };",
    ),
    // `step_agreement`.
    (
        "use crate::Alpha;\n",
        "use crate::utils::both_steps::both_steps;\nuse crate::Alpha;\n",
    ),
    (
        "let generated = step(node, event).alpha(oracle)?;",
        "let given = match both_steps(node, event) {\n            Ok(given) => given,\n            \
         Err(failure) => return Ok(Some(failure)),\n        };\n        let generated = \
         given.alpha(oracle)?;",
    ),
    (
        "        self.obligation_claims(f)\n    }\n",
        "        writeln!(\n            f,\n            \"- **Step in place.** `step_in_place` leaves \
         the node that `step` gives and gives its outbox, \\\n             on every pair of the \
         claims of step agreement that name pairs compared. No analysis extends \\\n             \
         this to other pairs. *Compared as Rust values* with `step`.\"\n        )?;\n        \
         self.obligation_claims(f)\n    }\n",
    ),
];

impl CheckCrate<'_> {
    /// The file that compares `step_in_place` with `step`, for a core that has it.
    pub(super) fn in_place_file(&self) -> Option<(&'static str, &'static str)> {
        self.generated.steps_in_place().then_some(BOTH_STEPS)
    }

    /// `text`, saying what [`IN_PLACE`] lists when the core steps in place; `path` is its file.
    pub(super) fn in_place(&self, path: &str, text: &str) -> String {
        let mut said = text.to_owned();
        if self.generated.steps_in_place() && path != BOTH_STEPS.0 {
            for (without, with) in IN_PLACE {
                said = said.replace(without, with);
            }
        }
        said
    }
}
