// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::collections::{BTreeMap, HashMap};

use tla_tools_resolve::{Builtin, DefBody, Expr, ExprKind};
use ultrastate_tla::{
    Field, FunctionType, IntDomain, Location, NodeTypes, RecordType, TlaModel, TlaType, UnionType,
};

use crate::utils::names::upper;
use crate::{GenError, IntRange, RustType, TypeDef, TypeField, TypeKind, TypeTable, TypeVariant};

impl TypeTable {
    /// The types of `model`'s node: `Node`, then `Event` after the unions it joins, then
    /// `Message`, then `LocalEvent` if the model defines it. Each type comes after the types its
    /// fields use.
    ///
    /// # Errors
    /// - [`GenError::Subset`] when `Node`, `Event` or `Message` has no `TLA-core` type;
    /// - [`GenError::Unsupported`] when a type has no Rust form here: an unnamed record, union
    ///   or enumeration, a tuple, a subset of other than integers in `0..64`, or a function over
    ///   other than `0..n`.
    pub fn read(model: &TlaModel) -> Result<Self, GenError> {
        let types = NodeTypes::read(model)?;
        let mut table = Self {
            defs: Vec::new(),
            domains: BTreeMap::new(),
            int_range: IntRange::point(0),
            field_values: HashMap::new(),
            anonymous: 0,
        };
        let _node = table.classify(model, &TlaType::Record(types.node().clone()))?;
        let _event = table.classify(model, &TlaType::Union(types.event().clone()))?;
        let _message = table.classify(model, &TlaType::Union(types.message().clone()))?;
        if types.event().name() != Some("Event") {
            // `Event` names another union, as `Event == Message` does: `Event` gets its variants.
            let variants = table
                .union_variants(named(types.event().name(), "Event")?)?
                .to_vec();
            let at = definition_at(model, "Event");
            table
                .defs
                .push(TypeDef::new("Event", TypeKind::Union(variants), at));
        }
        if model.module().definition("LocalEvent").is_some() {
            let _local = table.classify(model, &model.type_of("LocalEvent")?)?;
        }
        Ok(table)
    }

    /// The Rust type of `ty`, with every named type it uses defined.
    pub(crate) fn classify(
        &mut self,
        model: &TlaModel,
        ty: &TlaType,
    ) -> Result<RustType, GenError> {
        match ty {
            TlaType::Bool(_) => Ok(RustType::Bool),
            TlaType::Int(domain) => self.int_type(domain),
            TlaType::Enum(strings) => {
                let name = named(strings.name(), "a set of strings")?;
                if !self.is_defined(name) {
                    let kind = TypeKind::Enum(strings.values().to_vec());
                    self.defs
                        .push(TypeDef::new(name, kind, definition_at(model, name)));
                }
                Ok(RustType::Enum(name.to_owned()))
            }
            TlaType::Subset(element) => self.bits_type(element),
            TlaType::Function(function) => self.array_type(model, function),
            TlaType::Record(record) => self.record_type(model, record),
            TlaType::Union(union) => self.union_type(model, union),
            TlaType::Tuple(_) => Err(GenError::unsupported("a Cartesian product", None)),
        }
    }

    /// `Int` over `domain`, whose values join the integers met.
    fn int_type(&mut self, domain: &IntDomain) -> Result<RustType, GenError> {
        let (Some(lo), Some(hi)) = (domain.lower(), domain.upper()) else {
            return Err(GenError::unsupported("an empty set of integers", None));
        };
        self.note(domain.values());
        Ok(RustType::Int(IntRange::new(lo, hi)))
    }

    /// The domain constant of `domain`, registered: the definition's name in upper case.
    fn domain_constant(&mut self, domain: &IntDomain) -> String {
        let name = domain.name().map_or_else(|| self.anonymous_domain(), upper);
        self.register_domain(&name, domain.values().to_vec());
        name
    }

    /// `Set` for the subsets of `element`, a set of integers in `0..64`.
    fn bits_type(&mut self, element: &TlaType) -> Result<RustType, GenError> {
        let TlaType::Int(domain) = element else {
            return Err(GenError::unsupported("SUBSET of other than integers", None));
        };
        if !domain.values().iter().all(|v| (0..64).contains(v)) {
            return Err(GenError::unsupported(
                "SUBSET of integers outside 0..64, which a bitset does not hold",
                None,
            ));
        }
        Ok(RustType::Bits(self.domain_constant(domain)))
    }

    /// An array for the functions of `function`, whose domain is `0..n`.
    fn array_type(
        &mut self,
        model: &TlaModel,
        function: &FunctionType,
    ) -> Result<RustType, GenError> {
        let TlaType::Int(domain) = function.domain() else {
            return Err(GenError::unsupported(
                "a function over other than integers",
                None,
            ));
        };
        let zero_based = (0_i64..).zip(domain.values()).all(|(i, v)| i == *v);
        if !zero_based {
            return Err(GenError::unsupported(
                "a function over other than 0..n",
                None,
            ));
        }
        let dom = self.domain_constant(domain);
        let range = self.classify(model, function.range())?;
        Ok(RustType::Array(dom, domain.values().len(), Box::new(range)))
    }

    /// The struct of `record`, defined after its fields' types.
    fn record_type(&mut self, model: &TlaModel, record: &RecordType) -> Result<RustType, GenError> {
        let name = named(record.name(), "a set of records")?;
        if !self.is_defined(name) {
            let fields = self.fields(model, record.fields())?;
            let at = definition_at(model, name);
            self.defs
                .push(TypeDef::new(name, TypeKind::Struct(fields), at));
        }
        Ok(RustType::Struct(name.to_owned()))
    }

    /// The enum of `union`, defined after the unions its definition joins and its fields' types.
    fn union_type(&mut self, model: &TlaModel, union: &UnionType) -> Result<RustType, GenError> {
        let name = named(union.name(), "a union of tagged records")?;
        if self.is_defined(name) {
            return Ok(RustType::Union(name.to_owned()));
        }
        for part in union_parts(model, name) {
            if let Ok(TlaType::Union(joined)) = model.type_of(&part) {
                let _joined = self.union_type(model, &joined)?;
            }
        }
        let mut variants = Vec::new();
        for variant in union.variants() {
            let fields = self.fields(model, variant.fields())?;
            for (field, typed) in variant.fields().iter().zip(&fields) {
                if let (TlaType::Int(domain), true) = (field.ty(), typed.ty().is_int()) {
                    let key = (variant.tag().to_owned(), field.name().to_owned());
                    let _previous = self.field_values.insert(key, domain.values().to_vec());
                }
            }
            variants.push(TypeVariant::new(variant.tag(), fields));
        }
        let at = definition_at(model, name);
        self.defs
            .push(TypeDef::new(name, TypeKind::Union(variants), at));
        Ok(RustType::Union(name.to_owned()))
    }

    /// `fields` with their Rust types.
    fn fields(&mut self, model: &TlaModel, fields: &[Field]) -> Result<Vec<TypeField>, GenError> {
        fields
            .iter()
            .map(|f| {
                Ok(TypeField::new(
                    f.name(),
                    self.classify(model, f.ty())?,
                    f.location().clone(),
                ))
            })
            .collect()
    }

    /// Whether a type named `name` is defined.
    fn is_defined(&self, name: &str) -> bool {
        self.defs.iter().any(|def| def.name() == name)
    }
}

/// `name`, or the refusal of an unnamed `what`: a Rust type needs a name.
fn named<'n>(name: Option<&'n str>, what: &str) -> Result<&'n str, GenError> {
    name.ok_or_else(|| GenError::unsupported(format!("{what} that no definition names"), None))
}

/// Where the definition `name` stands.
fn definition_at(model: &TlaModel, name: &str) -> Location {
    let module = model.module();
    module.definition(name).map_or_else(
        || Location::new("?", 0, 0),
        |def| module.definition_location(def),
    )
}

/// The definitions without arguments that the definition `name` joins with `\cup`.
fn union_parts(model: &TlaModel, name: &str) -> Vec<String> {
    let module = model.module();
    let Some(union) = module.definition(name) else {
        return Vec::new();
    };
    let DefBody::Expr(body) = &module.spec().def(union).body else {
        return Vec::new();
    };
    let mut parts = Vec::new();
    flatten(body, &mut parts);
    parts
        .into_iter()
        .filter_map(|part| {
            if let ExprKind::Call { def, args, .. } = &part.kind
                && args.is_empty()
                && !module.is_standard(*def)
            {
                Some(module.definition_name(*def).to_owned())
            } else {
                None
            }
        })
        .collect()
}

/// The parts of the union `expr`, through nested `\cup`.
fn flatten<'e>(expr: &'e Expr, parts: &mut Vec<&'e Expr>) {
    if let ExprKind::Builtin {
        op: Builtin::Cup,
        args,
    } = &expr.kind
    {
        for arg in args {
            flatten(arg, parts);
        }
    } else {
        parts.push(expr);
    }
}
