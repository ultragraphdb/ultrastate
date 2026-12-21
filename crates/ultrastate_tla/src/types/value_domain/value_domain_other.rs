// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use tla_tools_eval::Value;

use super::ValueDomain;
use super::value_domain_kind::Kind;

impl ValueDomain {
    /// A value that differs from the first, the one at index 0, in every part that has two
    /// values: the parts of a function are its values, those of a tuple or a record its
    /// components, part within part; any other value is one part. `None` for an empty domain.
    pub(crate) fn other(&self) -> Option<Value> {
        match &self.kind {
            Kind::List(_) | Kind::Ints(_) | Kind::Subset(_) | Kind::Union(_) | Kind::Seq { .. } => {
                self.get(1).or_else(|| self.get(0))
            }
            Kind::Function { keys, range } => {
                let pairs = keys.iter().map(|key| Some((key.clone(), range.other()?)));
                Value::function(pairs.collect::<Option<Vec<_>>>()?).ok()
            }
            Kind::Tuple(parts) => {
                let values = parts.iter().map(Self::other);
                Some(Value::tuple(values.collect::<Option<Vec<_>>>()?))
            }
            Kind::Record(names, parts, first) => {
                let values = names.iter().zip(parts).map(|(name, part)| {
                    // The first value is the sentinel, whose field is not the part's first.
                    let taken = first.as_ref().and_then(|record| record.field(*name).ok());
                    let value = match taken {
                        None => part.other(),
                        Some(taken) => (part.get(0).into_iter().chain(part.other()))
                            .find(|value| !value.equals(&taken).unwrap_or(false))
                            .or_else(|| part.get(0)),
                    };
                    Some((*name, value?))
                });
                Some(Value::record(values.collect::<Option<Vec<_>>>()?))
            }
        }
    }
}
