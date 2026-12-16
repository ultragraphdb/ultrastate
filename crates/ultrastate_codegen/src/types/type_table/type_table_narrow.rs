// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use crate::utils::code::variant;
use crate::utils::names::snake;
use crate::{GenError, RustType, TypeTable};

impl TypeTable {
    /// Whether the union `big` has a `From` impl from the union `small`: every variant of
    /// `small` is one of `big`'s, and `big` has more, or is `Event`, which a node without local
    /// events makes equal to its `Message`.
    pub(crate) fn converts(&self, small: &str, big: &str) -> bool {
        let (Ok(svs), Ok(bvs)) = (self.union_variants(small), self.union_variants(big)) else {
            return false;
        };
        let larger = bvs.len() > svs.len() || (big == "Event" && bvs.len() == svs.len());
        small != big && larger && svs.iter().all(|v| bvs.contains(v))
    }

    /// Notes that the printed code narrows a value of the union `big` to the union `small`,
    /// whose variants all belong to `big`, through [`TypeTable::narrowing_name`].
    pub(crate) fn use_narrowing(&mut self, small: &str, big: &str) {
        let _new = self.narrowings.insert((small.to_owned(), big.to_owned()));
    }

    /// For each narrowing the printed code calls, the narrower union's name and the function
    /// [`TypeTable::narrowing_name`] gives, which maps each of the wider union's variants to the
    /// variant of the same tag.
    ///
    /// # Errors
    /// [`GenError::Internal`] for a union the table lacks.
    pub(super) fn narrowings_code(&self) -> Result<Vec<(String, String)>, GenError> {
        let mut out = Vec::new();
        for (small, big) in &self.narrowings {
            let svs = self.union_variants(small)?;
            let mut arms = Vec::new();
            for v in svs {
                let fields: Vec<String> = v.fields().iter().map(|f| snake(f.name())).collect();
                let inner = fields.join(", ");
                arms.push(format!(
                    "            {} => Some({}),",
                    variant(big, v.tag(), &inner),
                    variant(small, v.tag(), &inner)
                ));
            }
            if self.union_variants(big)?.len() > svs.len() {
                arms.push("            _ => None,".to_owned());
            }
            let fill = self.filler(&RustType::union(small))?;
            out.push((
                small.clone(),
                format!(
                    "impl {small} {{\n    /// `x` as the `{small}` of its tag. A context that expects a `{small}` \
                     receives one by T3, so\n    /// the fallback is never taken.\n    \
                     pub(crate) fn {}(x: {big}) -> Self {{\n        let found = match x {{\n{}\n        }};\n        \
                     debug_assert!(found.is_some(), \"a value of {small} (T3)\");\n        \
                     found.unwrap_or({fill})\n    }}\n}}\n",
                    self.narrowing_name(small, big),
                    arms.join("\n")
                ),
            ));
        }
        Ok(out)
    }
}
