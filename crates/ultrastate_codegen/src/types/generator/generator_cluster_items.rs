// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use ultrastate_tla::{ClusterShape, TlaModel};

use super::generator_cluster::action_name;
use super::generator_cluster_code::{ClusterCode, DERIVE};
use crate::utils::names::cite;
use crate::utils::wrap::{item_doc, method_doc};
use crate::{GenError, RustType, TypeItem};

impl ClusterCode {
    /// The `impl` block of `next`: the step of `Next`'s action for one action, `None` where the
    /// change guard is false.
    ///
    /// # Errors
    /// [`GenError::Unsupported`] when the step result's `out` is neither an `Option` nor a
    /// sequence of messages.
    pub(super) fn next_code(
        &self,
        model: &TlaModel,
        shape: &ClusterShape<'_>,
    ) -> Result<String, GenError> {
        let module = model.module();
        let (p, e, r, slot) = (&self.node, &self.event, &self.result, &self.slot);
        let nodes = self.field_name(shape.nodes().index());
        let net = self.field_name(shape.net().index());
        let (sent_known, send) = self.sent_code(&net)?;
        let history: String = self
            .history
            .iter()
            .map(|(name, value)| format!("        let {name} = {value};\n"))
            .collect();
        let all: Vec<&str> = self.fields.iter().map(|(f, _, _)| f.as_str()).collect();
        let doc = method_doc(&format!(
            "`{action}({p}, {e})` ({at}) for `action`, one of `self.actions()`: the next state, or \
             `None` where the step changes no node and sends no message `{net_tla}` lacks.",
            action = module.definition_name(shape.action()),
            at = cite(&module.definition_location(shape.action())),
            net_tla = self.field_tla(shape.net().index()),
        ));
        Ok(format!(
            "impl {name} {{\n{doc}    \
             #[must_use]\n    pub fn next(&self, action: {action_ty}) -> Option<Self> {{\n        \
             let ({p}, {e}) = (action.node(), action.event());\n        \
             let {r} = {step}(at(&self.{nodes}, {p}), {e});\n        \
             if {r}.node == at(&self.{nodes}, {p}) && {sent_known} {{\n            return None;\n        }}\n\
             {history}        let mut {nodes} = self.{nodes};\n        \
             if let Some({slot}) = at_mut(&mut {nodes}, {p}) {{\n            *{slot} = {r}.node;\n        }}\n        \
             let mut {net} = self.{net};\n        {send}\n        Some(Self {{ {fields} }})\n    }}\n}}\n",
            name = self.name,
            action_ty = action_name(),
            step = self.step,
            fields = all.join(", "),
        ))
    }

    /// For the step result's `out`, an `Option` or a sequence of messages: the condition that
    /// `net` holds every message it sends, and the code that adds them to the local `net`.
    ///
    /// # Errors
    /// [`GenError::Unsupported`] when `out` is neither.
    fn sent_code(&self, net: &str) -> Result<(String, String), GenError> {
        let (r, m) = (&self.result, &self.message);
        match &self.out {
            RustType::Opt(_) => Ok((
                format!("{r}.out.is_none_or(|{m}| self.{net}.contains({m}))"),
                format!(
                    "if let Some({m}) = {r}.out {{\n            {net} = {net}.with({m});\n        }}"
                ),
            )),
            RustType::Seq(..) => Ok((
                format!("{r}.out.iter().all(|{m}| self.{net}.contains({m}))"),
                format!(
                    "for {m} in {r}.out.iter() {{\n            {net} = {net}.with({m});\n        }}"
                ),
            )),
            RustType::Int(_)
            | RustType::Bool
            | RustType::Enum(_)
            | RustType::Bits(_)
            | RustType::Array(..)
            | RustType::Struct(..)
            | RustType::Union(..)
            | RustType::Subset(..)
            | RustType::Unknown => Err(GenError::unsupported(
                "a step result whose out is neither an Option nor a sequence of messages",
                None,
            )),
        }
    }
}

/// The state struct, `init` and the getters.
pub(super) fn state_code(code: &ClusterCode, model: &TlaModel, shape: &ClusterShape<'_>) -> String {
    let module = model.module();
    let mut fields = Vec::new();
    let mut inits = Vec::new();
    let mut getters = Vec::new();
    for (((field, ty, tla), init), typed) in code.fields.iter().zip(&code.init).zip(&code.typed_at)
    {
        let storage = ty.storage_type().unwrap_or_default();
        let doc = format!("`{tla}` ({})", cite(typed));
        fields.push(format!("    /// {doc}.\n    {field}: {storage},"));
        inits.push(format!("{field}: {init}"));
        let (returns, read) = if matches!(ty, RustType::Array(..)) {
            (format!("&{storage}"), format!("&self.{field}"))
        } else {
            (
                ty.compute_type().unwrap_or_default(),
                ty.load(&format!("self.{field}")),
            )
        };
        getters.push(format!(
            "    /// {doc}.\n    #[must_use]\n    pub fn {field}(&self) -> {returns} {{\n        {read}\n    }}"
        ));
    }
    let declared = module
        .spec()
        .variables
        .first()
        .map(|v| format!(" ({})", cite(&module.location(v.module, v.span.start))))
        .unwrap_or_default();
    format!(
        "/// The state of the cluster of `{source}.tla`: its `VARIABLES`{declared}.\n{DERIVE}\npub struct {name} {{\n{fields}\n}}\n\n\
         impl {name} {{\n    /// `{init}` ({at}): the initial state, the only one `{init}` admits.\n    #[must_use]\n    \
         pub fn init() -> Self {{\n        Self {{ {inits} }}\n    }}\n\n{getters}\n}}\n",
        source = shape.module(),
        name = code.name,
        fields = fields.join("\n"),
        init = module.definition_name(shape.init()),
        at = cite(&module.definition_location(shape.init())),
        inits = inits.join(", "),
        getters = getters.join("\n\n"),
    )
}

/// The action type: a node taking an event.
pub(super) fn action_item(model: &TlaModel, shape: &ClusterShape<'_>) -> TypeItem {
    let module = model.module();
    let ids = module.definition_name(shape.node_ids());
    let name = action_name();
    let doc = item_doc(&format!(
        "An action of the cluster: the node `node` of `{ids}` takes `event`, as `{action}(p, e)` ({at}).",
        action = module.definition_name(shape.action()),
        at = cite(&module.definition_location(shape.action())),
    ));
    let def = format!(
        "{doc}{DERIVE}\npub struct {name} {{\n    /// The node, of `{ids}`.\n    node: i32,\n    /// The event.\n    event: Event,\n}}\n\n\
         impl {name} {{\n    /// The node `node` taking `event`.\n    pub(crate) fn new(node: i32, event: Event) -> Self {{\n        \
         Self {{ node, event }}\n    }}\n\n    /// The node, of `{ids}`.\n    #[must_use]\n    pub fn node(self) -> i32 {{\n        \
         self.node\n    }}\n\n    /// The event.\n    #[must_use]\n    pub fn event(self) -> Event {{\n        self.event\n    }}\n}}\n"
    );
    TypeItem::new(name, def)
}
