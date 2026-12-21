// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use syn::visit::{self, Visit};
use syn::{Attribute, File, Ident, Item, ItemImpl, ItemMod, ItemUse, Macro, Path, Type, UseTree};

/// The attributes of generated cores.
const ATTRIBUTES: [&str; 8] = [
    "doc", "derive", "must_use", "inline", "no_std", "forbid", "deny", "expect",
];

/// A search for the forms that the analysis would misread: state outside a function's arguments,
/// code that differs between builds, a name that means another item than its own, and a file that
/// is not read. Generated cores hold none. It finds slips of a generator; it is no defence against
/// source written to deceive it. The root file must be `no_std`.
pub(super) struct Guard<'a> {
    /// The names of the files, to which each `mod x;` must lead.
    files: &'a [&'a str],
    file: &'a str,
    found: Option<String>,
}

impl<'a> Guard<'a> {
    /// The first form in `parsed`, the file named `file` of `files`, that is refused.
    pub(super) fn refused(
        (file, parsed): (&'a str, &File),
        files: &'a [&'a str],
    ) -> Option<String> {
        let mut guard = Self {
            files,
            file,
            found: None,
        };
        let no_std = parsed
            .attrs
            .iter()
            .any(|attribute| attribute.path().is_ident("no_std"));
        guard.check(file != "src/lib.rs" || no_std, "the standard library");
        guard.visit_file(parsed);
        guard.found
    }

    /// Keeps `what` as the first refusal unless `allowed`.
    fn check(&mut self, allowed: bool, what: &str) {
        if !allowed && self.found.is_none() {
            self.found = Some(what.to_owned());
        }
    }

    /// Whether `mod name;` in this file leads to one of the files.
    fn leads_to_a_file(&self, name: &Ident) -> bool {
        let folder = match self.file.rsplit_once('/') {
            Some((folder, "lib.rs" | "mod.rs")) => folder,
            _ => self.file.trim_end_matches(".rs"),
        };
        let found = [
            format!("{folder}/{name}.rs"),
            format!("{folder}/{name}/mod.rs"),
        ];
        self.files
            .iter()
            .any(|file| found.iter().any(|path| path == file))
    }
}

/// The segments of `path`, joined.
fn text(path: &Path) -> String {
    let names: Vec<String> = path
        .segments
        .iter()
        .map(|part| part.ident.to_string())
        .collect();
    names.join("::")
}

/// Whether `methods` implement no trait, or `Debug`, or a conversion into `Event`. Every `==` is
/// then the derived one.
fn known_impl(methods: &ItemImpl) -> bool {
    methods
        .trait_
        .as_ref()
        .is_none_or(|(_, of, _)| match text(of).as_str() {
            "core::fmt::Debug" => true,
            "From" => matches!(&*methods.self_ty, Type::Path(into) if into.path.is_ident("Event")),
            _ => false,
        })
}

impl<'ast> Visit<'ast> for Guard<'_> {
    fn visit_attribute(&mut self, attribute: &'ast Attribute) {
        let name = text(attribute.path());
        self.check(
            ATTRIBUTES.contains(&name.as_str()),
            &format!("the attribute {name}"),
        );
    }

    fn visit_item(&mut self, item: &'ast Item) {
        let known = match item {
            Item::Const(_)
            | Item::Enum(_)
            | Item::Fn(_)
            | Item::Mod(_)
            | Item::Struct(_)
            | Item::Type(_)
            | Item::Use(_) => true,
            Item::Impl(methods) => known_impl(methods),
            _ => false,
        };
        self.check(known, "an item not known");
        visit::visit_item(self, item);
    }

    fn visit_item_mod(&mut self, module: &'ast ItemMod) {
        visit::visit_item_mod(self, module);
        let held = module.content.is_none() && self.leads_to_a_file(&module.ident);
        self.check(
            held,
            &format!("the module {} of no file given", module.ident),
        );
    }

    fn visit_item_use(&mut self, import: &'ast ItemUse) {
        visit::visit_item_use(self, import);
        let mut tree = &import.tree;
        while let UseTree::Path(path) = tree {
            let library = ["core", "alloc", "std"]
                .iter()
                .any(|name| path.ident == name);
            self.check(!library, "an import from the standard library");
            tree = &path.tree;
        }
        let plain = match tree {
            UseTree::Name(_) => true,
            UseTree::Group(group) => group
                .items
                .iter()
                .all(|item| matches!(item, UseTree::Name(_))),
            UseTree::Path(_) | UseTree::Rename(_) | UseTree::Glob(_) => false,
        };
        self.check(plain, "an import that names no item");
    }

    fn visit_expr_unsafe(&mut self, _: &'ast syn::ExprUnsafe) {
        self.check(false, "unsafe code");
    }

    fn visit_macro(&mut self, call: &'ast Macro) {
        let name = text(&call.path);
        let known = name == "assert" || name == "debug_assert";
        self.check(known, &format!("the macro {name}"));
    }
}
