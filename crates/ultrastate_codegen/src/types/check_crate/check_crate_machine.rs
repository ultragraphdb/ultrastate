// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The check crate of a single state machine: its model's state, which holds one node, and its
//! action, both of which the check crate defines itself, as the core has no cluster.

use ultrastate_tla::TlaModel;

use super::CheckCrate;
use crate::types::generated_cluster::ClusterParts;
use crate::utils::names::{pascal, snake};
use crate::utils::wrap::item_doc;
use crate::{GenError, GeneratedCluster, GeneratedCrate, RustType};

/// What the texts of a check crate say of a machine in place of what they say of a cluster.
pub(super) const MACHINE: [(&str, &str); 12] = [
    ("cluster", "machine"),
    (
        "use __CORE__::{Action, __CLUSTER__}",
        "use crate::{Action, __CLUSTER__}",
    ),
    ("use __CORE__::__CLUSTER__", "use crate::__CLUSTER__"),
    ("TlaModel::load(", "TlaModel::load_machine("),
    ("init_node(p)", "init_node()"),
    ("init_node({p})", "init_node()"),
    ("InitNode(p)", "InitNode"),
    ("InitNode({p})", "InitNode"),
    // A machine's state is not `Copy`, which a small one would have to be passed by value for.
    ("Box::new(*state)", "Box::new(state.clone())"),
    ("states.push(*successor)", "states.push(successor.clone())"),
    ("and on the {} nodes.", "and on the {} node."),
    (
        "        writeln!(f, \"- Bounds: {bounds}\")?;\n",
        "        writeln!(f, \"- Bounds: {bounds}\")?;\n        writeln!(\n            f,\n            \
         \"- Machine: `VARIABLE node`, `TypeOK == node \\\\in Node`, `Init == node = InitNode`, \\\n\
         \x20            `Next == \\\\E e \\\\in Event : node' = Step(node, e).node`\"\n        )?;\n",
    ),
];

/// The machine of `generated`, generated from `model`, as a cluster of one node: the state holds
/// it as an array, which the checks look a node up in.
///
/// # Errors
/// [`GenError::Unsupported`] when `InitNode` takes a parameter: a machine has one initial state.
pub(super) fn machine(
    generated: &GeneratedCrate,
    model: &TlaModel,
) -> Result<GeneratedCluster, GenError> {
    let module = model.module();
    let source = generated.source_module();
    let init = module.definition("InitNode");
    if let Some(def) = init.filter(|def| !module.spec().def(*def).params.is_empty()) {
        return Err(GenError::unsupported(
            format!(
                "a check crate of {source}.tla, whose InitNode takes a parameter: without a \
                 cluster {source} is a single state machine, whose InitNode takes none"
            ),
            Some(module.definition_location(def)),
        ));
    }
    Ok(GeneratedCluster::new(ClusterParts {
        name: format!("{}Machine", pascal(source)),
        source_module: source.to_owned(),
        types: Vec::new(),
        state: String::new(),
        events: None,
        impls: Vec::new(),
        claims: Vec::new(),
        left: Vec::new(),
        variables: vec![(
            "node".to_owned(),
            RustType::record("Node"),
            "node".to_owned(),
        )],
        nodes: "nodes".to_owned(),
    }))
}

impl CheckCrate<'_> {
    /// Whether the core is a single state machine, whose state and action this crate defines.
    pub(super) fn is_machine(&self) -> bool {
        self.generated.cluster().is_none()
    }

    /// What the crate's texts call the model.
    pub(super) fn kind(&self) -> &'static str {
        if self.is_machine() {
            "machine"
        } else {
            "cluster"
        }
    }

    /// The crate that defines the state and the action of the model.
    pub(super) fn states(&self) -> &str {
        if self.is_machine() {
            "crate"
        } else {
            &self.core
        }
    }

    /// The files of the state and the action of a machine, by path below `src/`; none for a
    /// cluster, whose core defines them.
    pub(super) fn machine_files(&self) -> Vec<(String, String)> {
        if !self.is_machine() {
            return Vec::new();
        }
        let state = self.cluster.name();
        vec![
            ("types/action/mod.rs".to_owned(), self.action_file()),
            (format!("types/{}/mod.rs", snake(state)), self.state_file()),
        ]
    }

    /// The file of a machine's action: an event.
    fn action_file(&self) -> String {
        format!(
            "//! The type `Action`.\n\nuse {core}::Event;\n\n/// An action of the machine: it takes \
             `event`.\n#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]\npub struct Action {{\n    \
             event: Event,\n}}\n\nimpl Action {{\n    /// The machine taking `event`.\n    \
             pub(crate) fn new(event: Event) -> Self {{\n        Self {{ event }}\n    }}\n\n    /// \
             The position of the machine's node among the nodes of its state.\n    #[must_use]\n    \
             pub fn node(self) -> {int} {{\n        0\n    }}\n\n    /// The event.\n    \
             #[must_use]\n    pub fn event(self) -> Event {{\n        self.event\n    }}\n}}\n",
            core = self.core,
            int = self.generated.compute_type()
        )
    }

    /// The file of the state of a machine: its node.
    fn state_file(&self) -> String {
        let name = self.cluster.name();
        let doc = item_doc(&format!(
            "The state of the machine of `{}.tla`: its node. The machine starts at `init_node` and \
             takes any event in any state, as `Init == node = InitNode` and `Next == \\E e \\in \
             Event : node' = Step(node, e).node` say.",
            self.cluster.source_module()
        ));
        format!(
            "//! The type `{name}`.\n\nuse std::sync::LazyLock;\n\nuse {core}::{{init_node, step, \
             Node}};\n\nuse crate::values::events;\nuse crate::Action;\n\n/// An action for each \
             event.\nstatic ACTIONS: LazyLock<Vec<Action>> =\n    LazyLock::new(|| \
             events().into_iter().map(Action::new).collect());\n\n{doc}#[derive(Clone, Debug, PartialEq, \
             Eq, Hash)]\npub struct {name} {{\n    nodes: [Node; 1],\n}}\n\nimpl {name} \
             {{\n    /// The initial state.\n    #[must_use]\n    pub fn init() -> Self {{\n        \
             Self {{\n            nodes: [init_node()],\n        }}\n    }}\n\n    /// The node.\n    \
             #[must_use]\n    pub fn node(&self) -> Node {{\n        let [node] = self.nodes;\n        \
             node\n    }}\n\n    /// The node, as the one element of an array.\n    #[must_use]\n    \
             pub fn nodes(&self) -> &[Node; 1] {{\n        &self.nodes\n    }}\n\n    /// The \
             actions of the state: every event.\n    #[must_use]\n    pub fn actions(&self) -> \
             &'static [Action] {{\n        &ACTIONS\n    }}\n\n    /// The state after `action`.\n    \
             #[must_use]\n    pub fn next(&self, action: Action) -> Option<Self> {{\n        \
             let node = step(self.node(), action.event()).node();\n        \
             Some(Self {{ nodes: [node] }})\n    }}\n}}\n",
            core = self.core
        )
    }
}
