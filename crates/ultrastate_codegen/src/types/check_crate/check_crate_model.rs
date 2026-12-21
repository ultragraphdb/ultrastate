// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use super::CheckCrate;
use crate::utils::names::snake;
use crate::utils::wrap::item_doc;

impl CheckCrate<'_> {
    /// The file of the model of the cluster: `init`, the actions of a state and `next`, the
    /// configuration the oracle loads and the variables in declaration order, and as
    /// properties the invariants the core translates.
    pub(super) fn model_file(&self) -> String {
        let (model, state) = (self.model_name(), self.cluster.name());
        let claims = self.cluster.claims();
        let ticked: Vec<String> = claims.iter().map(|c| format!("`{c}`")).collect();
        let properties = if claims.is_empty() {
            "none".to_owned()
        } else {
            ticked.join(", ")
        };
        let kind = self.kind();
        let doc = item_doc(&format!(
            "The {kind} of `{}.tla` as an `ultrastate_sweep` model: `{state}::init`, the \
             actions of a state and `next`, with the invariants the core translates as \
             properties: {properties}.",
            self.cluster.source_module()
        ));
        let declared = if self.is_machine() {
            "The variable of the machine's model.".to_owned()
        } else {
            format!(
                "The variables of `{}.tla`, in the order it declares them.",
                self.cluster.source_module()
            )
        };
        let vars: Vec<String> = self
            .cluster
            .variables()
            .iter()
            .map(|(_, _, tla)| format!("{tla:?}"))
            .collect();
        let (import, method) = if claims.is_empty() {
            ("Model", String::new())
        } else {
            let entries: String = claims
                .iter()
                .map(|c| {
                    format!(
                        "            Property::always(\"{c}\", |_, s: &{state}| s.{}()),\n",
                        snake(c)
                    )
                })
                .collect();
            (
                "{Model, Property}",
                format!(
                    "\n\n    fn properties(&self) -> Vec<Property<Self>> {{\n        vec![\n\
                     {entries}        ]\n    }}"
                ),
            )
        };
        format!(
            "//! The type `{model}`.\n\nuse {core}::{{Action, {state}}};\nuse ultrastate_sweep::\
             {import};\n\n{doc}#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]\n\
             #[non_exhaustive]\npub struct {model};\n\nimpl {model} {{\n    /// The file name \
             of the model's configuration.\n    pub const CONFIG: &'static \
             str = {config:?};\n\n    /// {declared}\n    pub const VARIABLES: [&'static str; {count}] = [{vars}];\n}}\
             \n\nimpl Model for {model} {{\n    type State = {state};\n    type Action = \
             Action;\n\n    fn init_states(&self) -> Vec<{state}> {{\n        \
             vec![{state}::init()]\n    }}\n\n    fn actions(&self, state: &{state}, actions: \
             &mut Vec<Action>) {{\n        actions.extend(state.actions());\n    }}\n\n    fn \
             next_state(&self, last_state: &{state}, action: Action) -> Option<{state}> {{\n        \
             last_state.next(action)\n    }}{method}\n}}\n",
            core = self.states(),
            config = self.config,
            count = vars.len(),
            vars = vars.join(", "),
        )
    }
}
