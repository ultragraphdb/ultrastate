// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use ultrastate_tla::{
    ClusterTypes, Field, NodeTypes, Sampler, TlaModel, TlaType, UnionType, Value, ValueDomain,
    Variant,
};

use super::draw;
use crate::RocqError;

/// The most draws for a value that differs from another.
const DRAWS: usize = 8;

/// The records of one tag.
pub(super) struct Tagged {
    pub(super) tag: String,
    /// The fields of the records, `tag` among them or not.
    fields: Vec<Field>,
    pub(super) domain: ValueDomain,
}

/// The sets a configuration gives the values of, as `tla-rs` reads them from the specification.
pub(super) struct TypesOf<'m> {
    model: &'m TlaModel,
    pub(super) node: TlaType,
    /// The fields of a node.
    pub(super) fields: Vec<Field>,
    pub(super) events: Vec<Tagged>,
    /// The type of each state variable, in declaration order.
    pub(super) variables: Vec<TlaType>,
}

impl<'m> TypesOf<'m> {
    pub(super) fn read(model: &'m TlaModel) -> Result<Self, RocqError> {
        let types = NodeTypes::read(model)?;
        let variables = ClusterTypes::read(model)?;
        let events = types.event().variants().iter().map(|variant| {
            Ok(Tagged {
                tag: variant.tag().to_owned(),
                fields: variant.fields().to_vec(),
                domain: records(model, variant)?,
            })
        });
        Ok(Self {
            model,
            node: TlaType::Record(types.node().clone()),
            fields: types.node().fields().to_vec(),
            events: events.collect::<Result<_, RocqError>>()?,
            variables: variables
                .variables()
                .iter()
                .map(|variable| variable.ty().clone())
                .collect(),
        })
    }

    /// The type of the field `name` of the events of the tag `tag`.
    pub(super) fn field(&self, tag: &str, name: &str) -> Result<&TlaType, RocqError> {
        let of_tag = self.events.iter().filter(|event| event.tag == tag);
        let mut fields = of_tag.flat_map(|event| &event.fields);
        let found = fields.find(|field| field.name() == name);
        let refuse = || RocqError::new(&format!("no field {name} of the tag {tag}"), None);
        Ok(found.ok_or_else(refuse)?.ty())
    }

    /// The values of `ty`.
    pub(super) fn domain(&self, ty: &TlaType) -> Result<ValueDomain, RocqError> {
        domain(self.model, ty)
    }

    /// Every value of `ty`.
    pub(super) fn all(&self, ty: &TlaType) -> Result<Vec<Value>, RocqError> {
        let domain = self.domain(ty)?;
        Ok((0..domain.size())
            .filter_map(|place| domain.get(place))
            .collect())
    }

    /// A value of `ty`; of a union, first a tag and then a record of it. `None` for an empty set.
    pub(super) fn any(&self, ty: &TlaType, rng: &mut Sampler) -> Result<Option<Value>, RocqError> {
        if let TlaType::Union(union) = ty {
            let variants = union.variants();
            let Some(variant) = variants.get(draw::place(rng, variants.len())) else {
                return Ok(None);
            };
            return Ok(drawn(&records(self.model, variant)?, rng));
        }
        Ok(drawn(&self.domain(ty)?, rng))
    }

    /// A value of `ty` other than `value`, if some draws find one.
    pub(super) fn other(
        &self,
        ty: &TlaType,
        value: &Value,
        rng: &mut Sampler,
    ) -> Result<Option<Value>, RocqError> {
        for _ in 0..DRAWS {
            let found = self.any(ty, rng)?;
            if let Some(found) = found.filter(|found| !same(found, value)) {
                return Ok(Some(found));
            }
        }
        Ok(None)
    }
}

/// Whether `tla-rs` finds both values equal.
pub(super) fn same(a: &Value, b: &Value) -> bool {
    a.equals(b).unwrap_or(false)
}

/// A value of `domain`.
pub(super) fn drawn(domain: &ValueDomain, rng: &mut Sampler) -> Option<Value> {
    domain.get(rng.below(domain.size()))
}

/// The records of the tag of `variant`.
fn records(model: &TlaModel, variant: &Variant) -> Result<ValueDomain, RocqError> {
    domain(
        model,
        &TlaType::Union(UnionType::new(None, vec![variant.clone()])),
    )
}

fn domain(model: &TlaModel, ty: &TlaType) -> Result<ValueDomain, RocqError> {
    ValueDomain::new(model, ty).map_err(|what| RocqError::new(&what, None))
}
