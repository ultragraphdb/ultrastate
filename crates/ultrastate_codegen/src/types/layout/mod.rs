// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

mod layout_files;

use crate::types::mod_file::ModFile;
use crate::utils::names::{pascal_of, snake};
use crate::{FnGroup, FnItem, GeneratedCrate};

/// The items of a generated crate, laid out one module per type and per arm of `step`.
pub(crate) struct Layout<'c> {
    generated: &'c GeneratedCrate,
}

impl<'c> Layout<'c> {
    pub(crate) fn new(generated: &'c GeneratedCrate) -> Self {
        Self { generated }
    }

    /// The modules: `lib.rs`, `constants`, `types` with a module per type, `step` with a
    /// module per arm, `operators`, `utils`, and `cluster` when the crate holds a cluster.
    pub(crate) fn modules(&self) -> Vec<ModFile> {
        let g = self.generated;
        let concat = |items: &[(String, String)]| {
            items
                .iter()
                .map(|(_, c)| c.clone())
                .collect::<Vec<_>>()
                .join("\n")
        };
        let mut mods = vec![
            ModFile::new(&[], true, "", Vec::new(), String::new()),
            ModFile::new(
                &["constants"],
                false,
                "The model's constants, the specification's constant operators, the domains and the local events.",
                g.constants()
                    .iter()
                    .map(|(n, _)| (n.clone(), true))
                    .collect(),
                concat(g.constants()),
            ),
            ModFile::new(
                &["types"],
                true,
                &format!("The types of the {}, one module each.", g.subject().noun()),
                Vec::new(),
                String::new(),
            ),
        ];
        for (name, code) in g.aliases() {
            let doc = format!("The type `{name}`.");
            mods.push(ModFile::new(
                &["types", &snake(name)],
                false,
                &doc,
                vec![(name.clone(), true)],
                code.clone(),
            ));
        }
        self.type_modules(&mut mods);
        self.function_modules(&mut mods);
        self.cluster_modules(&mut mods);
        mods
    }

    /// The module `cluster`: the state struct, a module per type of the cluster with the types
    /// its `impl` blocks define, and one per `impl` block of the state struct.
    fn cluster_modules(&self, mods: &mut Vec<ModFile>) {
        let Some(cluster) = self.generated.cluster() else {
            return;
        };
        let name = cluster.name();
        let doc = format!(
            "The cluster of `{}.tla`: its state `{name}`, its actions and its step `next`.",
            cluster.source_module()
        );
        let mut state = vec![(name.to_owned(), true)];
        let mut state_code = cluster.state().to_owned();
        if let Some((events, events_code)) = cluster.events() {
            state.push((events.clone(), true));
            state_code = format!("{state_code}\n{events_code}");
        }
        mods.push(ModFile::new(&["cluster"], true, &doc, state, state_code));
        for t in cluster.types() {
            let type_doc = format!("The type `{}`.", t.name());
            let defined = t.impls().iter().filter_map(|(suffix, _)| t.defined(suffix));
            let names = std::iter::once(t.name())
                .chain(defined)
                .map(|n| (n.to_owned(), true))
                .collect();
            let module = snake(t.name());
            let type_code = t
                .impls()
                .iter()
                .fold(t.def().to_owned(), |all, (_, more)| all + "\n" + more);
            mods.push(ModFile::new(
                &["cluster", &module],
                false,
                &type_doc,
                names,
                type_code,
            ));
        }
        for (suffix, code) in cluster.impls() {
            let impl_doc = match suffix.as_str() {
                "actions" => format!("The actions of `{name}`."),
                "next" => format!("The step of `{name}`."),
                _ => format!("The claims of `{name}`."),
            };
            let module = format!("{}_{suffix}", snake(name));
            mods.push(ModFile::new(
                &["cluster", &module],
                false,
                &impl_doc,
                Vec::new(),
                code.clone(),
            ));
        }
    }

    /// A module per type, with a child per trait implementation.
    fn type_modules(&self, mods: &mut Vec<ModFile>) {
        let g = self.generated;
        for t in g.types() {
            let module = snake(t.name());
            let small = t.impls().is_empty() && t.def().lines().count() <= 25;
            let type_doc = format!("The type `{}`.", t.name());
            let names = vec![(t.name().to_owned(), true)];
            mods.push(ModFile::new(
                &["types", &module],
                !small,
                &type_doc,
                names,
                t.def().to_owned(),
            ));
            for (suffix, code) in t.impls() {
                let name = t.name();
                let impl_doc = match suffix.as_str() {
                    "from" => format!("The conversions into `{name}`."),
                    "narrow" => format!("The narrowings into `{name}`."),
                    "case" => format!("The variants of `{name}` and their fields."),
                    "debug" => format!("`Debug` of `{name}`: that of its variant."),
                    _ => format!(
                        "The position of a `{name}` among all values of `{name}`, and its inverse."
                    ),
                };
                let child = format!("{module}_{suffix}");
                let defined = t.defined(suffix).map(|d| (d.to_owned(), true));
                mods.push(ModFile::new(
                    &["types", &module, &child],
                    false,
                    &impl_doc,
                    defined.into_iter().collect(),
                    code.clone(),
                ));
            }
        }
    }

    /// The modules `step`, one per arm, `operators` and `utils`.
    fn function_modules(&self, mods: &mut Vec<ModFile>) {
        self.step_modules(mods);
        let g = self.generated;
        let in_group = |group: FnGroup| g.functions().iter().filter(move |f| f.group() == group);
        let named = |f: &FnItem| (f.name().to_owned(), f.is_public());
        let ops_doc = format!(
            "The operators of {}.tla that `step` and `init_node` call.",
            g.source_module()
        );
        let ops_code = in_group(FnGroup::Op)
            .map(|f| {
                if f.is_public() {
                    f.code().to_owned()
                } else {
                    crate_visible(f.code())
                }
            })
            .collect::<Vec<_>>()
            .join("\n");
        mods.push(ModFile::new(
            &["operators"],
            false,
            &ops_doc,
            in_group(FnGroup::Op).map(named).collect(),
            ops_code,
        ));
        let helpers = g
            .helpers()
            .iter()
            .map(|(n, _)| (n.clone(), false))
            .collect();
        let helpers_code = g
            .helpers()
            .iter()
            .map(|(_, c)| crate_visible(c))
            .collect::<Vec<_>>()
            .join("\n");
        mods.push(ModFile::new(
            &["utils"],
            false,
            "The helpers the generated code calls.",
            helpers,
            helpers_code,
        ));
    }

    /// The module `step` and one module per arm.
    fn step_modules(&self, mods: &mut Vec<ModFile>) {
        let g = self.generated;
        let in_group = |group: FnGroup| g.functions().iter().filter(move |f| f.group() == group);
        let named = |f: &FnItem| (f.name().to_owned(), f.is_public());
        let step_doc = format!(
            "`step`: a {}'s next state and outgoing message for one event, one module per event.",
            g.subject().noun()
        );
        let step_code: Vec<&str> = in_group(FnGroup::Step).map(FnItem::code).collect();
        mods.push(ModFile::new(
            &["step"],
            true,
            &step_doc,
            in_group(FnGroup::Step).map(named).collect(),
            step_code.join("\n"),
        ));
        for f in in_group(FnGroup::Arm) {
            let module = f
                .name()
                .strip_prefix("step_")
                .unwrap_or(f.name())
                .to_owned();
            let arm_doc = format!("The arm of `step` for the event `{}`.", pascal_of(&module));
            let arm = vec![(f.name().to_owned(), false)];
            mods.push(ModFile::new(
                &["step", &module],
                false,
                &arm_doc,
                arm,
                crate_visible(f.code()),
            ));
        }
    }
}

/// `fn` at the start of a line as `pub(crate) fn`: an item other modules of the crate call.
fn crate_visible(code: &str) -> String {
    code.lines()
        .map(|l| {
            if l.starts_with("fn ") {
                format!("pub(crate) {l}")
            } else {
                l.to_owned()
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
        + "\n"
}
