// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use super::type_table_items::DERIVE;
use super::type_table_new::MOST_PARAMETERS;
use crate::utils::code::{case_name, case_variant, constructor_name};
use crate::utils::names::{cite, snake, variant_name};
use crate::utils::wrap::{item_doc, method_doc};
use crate::{GenError, TypeDef, TypeItem, TypeTable, TypeVariant};

/// The derives of a union's struct: those of every generated type but `Debug`, which prints its
/// variant.
const DERIVE_NO_DEBUG: &str = "#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]";

impl TypeTable {
    /// The union `def` of `variants`: a struct over the enum of its variants, whose field only
    /// the generated crate reaches, with a checked constructor per variant and the getter
    /// `case`; the enum, in the file `case`; and `Debug`, in the file `debug`. `field_vis` is
    /// the field's visibility: private in one file, `pub(crate) ` across files.
    ///
    /// # Errors
    /// [`GenError::Internal`] for a field type no expression fixed.
    pub(super) fn union_item(
        &self,
        def: &TypeDef,
        variants: &[TypeVariant],
        field_vis: &str,
    ) -> Result<TypeItem, GenError> {
        let name = def.name();
        let case = case_name(name);
        let at = cite(def.location());
        let mut methods = Vec::new();
        for v in variants {
            methods.push(self.variant_constructor(name, v)?);
        }
        methods.push(format!(
            "    /// The variant and its fields.\n    #[must_use]\n    pub fn case(self) -> {case} {{\n        \
             self.0\n    }}"
        ));
        let doc = item_doc(&format!(
            "`{name}` ({at}): a value of one of its variants, built by the checked constructor of \
             its tag and read through `case`."
        ));
        let code = format!(
            "{doc}{DERIVE_NO_DEBUG}\npub struct {name}({field_vis}{case});\n\n\
             impl {name} {{\n{}\n}}\n",
            methods.join("\n\n")
        );
        let mut item = TypeItem::new(name, code);
        item.add_type("case", &case, &case_code(name, &at, variants)?);
        item.add_impl(
            "debug",
            &format!(
                "impl core::fmt::Debug for {name} {{\n    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) \
                 -> core::fmt::Result {{\n        core::fmt::Debug::fmt(&self.0, f)\n    }}\n}}\n"
            ),
        );
        Ok(item)
    }

    /// The checked constructor of the variant `v` of the union `union`: `None` when a field lies
    /// outside its set. A variant without fields has an unchecked one.
    fn variant_constructor(&self, union: &str, v: &TypeVariant) -> Result<String, GenError> {
        let function = constructor_name(v.tag());
        let tag = v.tag();
        if v.fields().is_empty() {
            return Ok(format!(
                "{}    #[must_use]\n    pub fn {function}() -> Self {{\n        Self({})\n    }}",
                method_doc(&format!("The variant `{tag}`.")),
                case_variant(union, tag, "")
            ));
        }
        let tla = self
            .unions
            .get(union)
            .and_then(|typed| typed.variant(tag))
            .map(|typed| typed.fields());
        let (params, checks, inits) = self.checked_fields(v.fields(), tla)?;
        let (doc, check) = if checks.is_empty() {
            (
                "never `None`, as every value of each field's type lies in its set",
                String::new(),
            )
        } else {
            (
                "`None` when one lies outside its set",
                format!(
                    "        let valid = {};\n        if !valid {{\n            return None;\n        }}\n",
                    checks.join(" && ")
                ),
            )
        };
        let expect = if params.len() > MOST_PARAMETERS {
            "    #[expect(clippy::too_many_arguments, reason = \"a parameter per field\")]\n"
        } else {
            ""
        };
        Ok(format!(
            "{}    #[must_use]\n{expect}    pub fn {function}({}) -> Option<Self> {{\n{check}        \
             Some(Self({}))\n    }}",
            method_doc(&format!(
                "The variant `{tag}` of these field values; {doc}."
            )),
            params.join(", "),
            case_variant(union, tag, &inits.join(", "))
        ))
    }
}

/// The enum of the variants of the union `union`, cited at `at`: a unit variant for a tag
/// without fields.
fn case_code(union: &str, at: &str, variants: &[TypeVariant]) -> Result<String, GenError> {
    let mut out = Vec::new();
    for v in variants {
        let mut fields = Vec::new();
        for field in v.fields() {
            fields.push(format!(
                "        /// `{}` ({}).\n        {}: {},",
                field.name(),
                cite(field.location()),
                snake(field.name()),
                field.ty().storage_type()?
            ));
        }
        let (tag, variant) = (v.tag(), variant_name(v.tag()));
        out.push(if fields.is_empty() {
            format!("    /// `tag = \"{tag}\"`.\n    {variant},")
        } else {
            format!(
                "    /// `tag = \"{tag}\"`.\n    {variant} {{\n{}\n    }},",
                fields.join("\n")
            )
        });
    }
    let doc = item_doc(&format!(
        "The variants of `{union}` ({at}) and their fields, as `{union}::case` gives them."
    ));
    Ok(format!(
        "{doc}{DERIVE}\npub enum {} {{\n{}\n}}\n",
        case_name(union),
        out.join("\n")
    ))
}
