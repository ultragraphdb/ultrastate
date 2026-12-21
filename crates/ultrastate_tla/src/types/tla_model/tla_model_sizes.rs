// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::collections::HashMap;
use std::sync::Arc;

use tla_tools_eval::{ConstBinding, Evaluator, Value};
use tla_tools_resolve::{ConstId, RootName};
use tla_tools_value::Symbol;

use crate::utils::resized;
use crate::{LoadError, ModelConstant, ModelSizes, TlaModel};

impl TlaModel {
    /// This model with the integer constants of the root module at `sizes`: what a core of
    /// other sizes than the model's is generated from. An interval over constants takes the
    /// sizes; `tla-rs` holds neither the sizes nor the configuration's values of these constants,
    /// so every evaluation that reads one is refused.
    ///
    /// # Errors
    /// [`LoadError::Sizes`] unless `sizes` gives each integer constant of the root module that
    /// the configuration gives, and no other constant.
    pub fn with_sizes(&self, sizes: &ModelSizes) -> Result<Self, LoadError> {
        let refuse = |message: String| LoadError::Sizes {
            file: sizes.name().to_owned(),
            message,
        };
        let integers: HashMap<&str, ConstId> =
            self.root_integers().map(|(n, id, _)| (n, id)).collect();
        if let Some(name) = sizes
            .values()
            .keys()
            .find(|n| !integers.contains_key(n.as_str()))
        {
            return Err(refuse(format!(
                "the model has no integer constant {name}, so it has no size"
            )));
        }
        let mut resized = HashMap::new();
        for (name, id) in integers {
            let size = sizes.values().get(name).ok_or_else(|| {
                refuse(format!(
                    "no size of the constant {name}, an integer of the model"
                ))
            })?;
            let _new = resized.insert(id, *size);
        }
        let mut model = self.clone();
        for (id, size) in &resized {
            let index = id.index();
            if let Some(binding) = model.bindings.get_mut(index) {
                // A text: `tla-rs` refuses to calculate with it, and to compare it with an integer.
                *binding = ConstBinding::Value(Value::Str(Symbol::intern("a resized constant")));
            }
            if let Some(constant) = model.constants.get_mut(index) {
                *constant = ModelConstant::new(constant.name(), &size.to_string());
            }
        }
        model.evaluator = Evaluator::new(model.module.shared_spec(), model.bindings.clone())
            .with_overrides(model.overrides.clone());
        model.sizes = Some(Arc::new(resized));
        Ok(model)
    }

    /// The model's own sizes: the integer constants of the root module as the configuration gives
    /// them.
    #[must_use]
    pub fn own_sizes(&self) -> ModelSizes {
        let values = self
            .root_integers()
            .map(|(name, _, value)| (name.to_owned(), value));
        ModelSizes::new("the model", values.collect())
    }

    /// Whether the model has an integer constant with a size of its own.
    #[must_use]
    pub fn is_resized(&self) -> bool {
        self.sizes.as_ref().is_some_and(|sizes| !sizes.is_empty())
    }

    /// Where the definition `name`, or one it reaches, reads a resized constant, naming it; `None`
    /// when it reads none.
    #[must_use]
    pub fn resized_read(&self, name: &str) -> Option<String> {
        let def = self.module.definition(name)?;
        resized::find_in_definition(self, def)
    }

    /// The size of the constant `id`, if it is resized.
    pub(crate) fn resized(&self, id: ConstId) -> Option<i64> {
        self.sizes.as_ref()?.get(&id).copied()
    }

    /// The integer constants of the root module: each one's name, id and value.
    fn root_integers(&self) -> impl Iterator<Item = (&str, ConstId, i64)> {
        let spec = self.module.spec();
        (spec.constants.iter()).filter_map(|declared| {
            let name = declared.name.as_str();
            let Some(RootName::Const(id)) = spec.lookup(name) else {
                return None;
            };
            Some((name, id, self.integer_constant(id)?))
        })
    }
}
