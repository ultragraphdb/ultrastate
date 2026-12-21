// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::collections::{BTreeMap, BTreeSet, HashMap};

use tla_tools_resolve::{Builtin, DefBody, Expr, ExprKind};
use ultrastate_tla::{
    Field, FunctionType, IntDomain, Location, NodeTypes, RecordType, TlaModel, TlaType, UnionType,
};

use super::MOST_LISTED;
use crate::types::domain_source::DomainSource;
use crate::utils::names::{is_variant_name, upper, variant_name};
use crate::{
    GenError, IntRange, IntStorage, RustType, SetDomain, TypeDef, TypeField, TypeKind, TypeTable,
    TypeVariant,
};

impl TypeTable {
    /// The types of `model`'s node: `Node`, then `Event` after the unions it joins, then
    /// `Message`, then the step's result type `NodeOut` and `LocalEvent` if the model defines
    /// them. Each type comes after the types its fields use.
    ///
    /// # Errors
    /// - [`GenError::Subset`] when `Node`, `Event` or `Message` has no `TLA-core` type;
    /// - [`GenError::Unsupported`] when a type has no Rust form here: an unnamed record, union
    ///   or enumeration, a tuple, a subset of other than integers in `0..64`, or a function over
    ///   other than `0..n`.
    pub fn read(model: &TlaModel) -> Result<Self, GenError> {
        Self::read_as(model, IntStorage::Signed)
    }

    /// [`TypeTable::read`] for a crate that holds integers as `storage` says.
    ///
    /// # Errors
    /// The errors of [`TypeTable::read`], and [`GenError::Range`] for an integer domain with a
    /// negative value that `storage` does not hold.
    pub fn read_as(model: &TlaModel, storage: IntStorage) -> Result<Self, GenError> {
        let types = NodeTypes::read(model)?;
        let mut table = Self {
            storage,
            is_resized: model.is_resized(),
            resized_unions: BTreeMap::new(),
            defs: Vec::new(),
            domains: BTreeMap::new(),
            sources: BTreeMap::new(),
            reserved: reserved_names(model),
            int_range: IntRange::point(0),
            set_values: None,
            field_values: HashMap::new(),
            anonymous: 0,
            seq_ops: BTreeMap::new(),
            shared_seqs: BTreeSet::new(),
            same_values: BTreeMap::new(),
            narrowings: BTreeSet::new(),
            set_ops: BTreeMap::new(),
            proved: false,
            records: BTreeMap::new(),
            unions: BTreeMap::new(),
            typed_by: BTreeMap::new(),
            built_in: BTreeMap::new(),
        };
        let node = TlaType::Record(types.node().clone());
        let _node = table.classify(model, &node, &definition_at(model, "Node"))?;
        let event = TlaType::Union(types.event().clone());
        let _event = table.classify(model, &event, &definition_at(model, "Event"))?;
        let message = TlaType::Union(types.message().clone());
        let _message = table.classify(model, &message, &definition_at(model, "Message"))?;
        if types.event().name() != Some("Event") {
            // `Event` names another union, as `Event == Message` does: `Event` gets its variants.
            let variants = table
                .union_variants(named(types.event().name(), "Event")?)?
                .to_vec();
            let at = definition_at(model, "Event");
            let _typed = table
                .unions
                .insert("Event".to_owned(), types.event().clone());
            table
                .defs
                .push(TypeDef::new("Event", TypeKind::Union(variants), at));
        }
        if let Some(result) = types.step_result() {
            let result = TlaType::Record(result.clone());
            let _result = table.classify(model, &result, &definition_at(model, "NodeOut"))?;
        }
        if model.module().definition("LocalEvent").is_some() {
            let local = model.type_of("LocalEvent")?;
            let _local = table.classify(model, &local, &definition_at(model, "LocalEvent"))?;
        }
        Ok(table)
    }

    /// The Rust type of `ty`, written at `at`, with every named type it uses defined.
    pub(crate) fn classify(
        &mut self,
        model: &TlaModel,
        ty: &TlaType,
        at: &Location,
    ) -> Result<RustType, GenError> {
        match ty {
            TlaType::Bool(_) => Ok(RustType::Bool),
            TlaType::Int(domain) => self.int_type(domain, at),
            TlaType::Enum(strings) => {
                let name = named(strings.name(), "a set of strings")?;
                self.check_unlike_seq(model, name)?;
                if !self.is_defined(name) {
                    let defined_at = definition_at(model, name);
                    let values = strings.values().iter().map(String::as_str);
                    check_variant_names(name, values, &defined_at)?;
                    let kind = TypeKind::Enum(strings.values().to_vec());
                    self.defs.push(TypeDef::new(name, kind, defined_at));
                }
                Ok(RustType::Enum(name.to_owned()))
            }
            TlaType::Subset(element) => self.bits_type(model, element, at),
            TlaType::Function(function) => self.array_type(model, function, at),
            TlaType::Record(record) => self.record_type(model, record),
            TlaType::Union(union) => self.union_type(model, union),
            TlaType::Tuple(_) => Err(GenError::unsupported("a Cartesian product", None)),
            TlaType::Seq(seq) => self.seq_type(model, seq, at),
        }
    }

    /// `Int` over `domain`, whose values join the integers met.
    fn int_type(&mut self, domain: &IntDomain, at: &Location) -> Result<RustType, GenError> {
        let (Some(lo), Some(hi)) = (domain.lower(), domain.upper()) else {
            return Err(GenError::unsupported("an empty set of integers", None));
        };
        self.note(domain.values(), domain.name(), Some(at))?;
        Ok(RustType::Int(IntRange::new(lo, hi)))
    }

    /// The domain constant of `domain`, written at `at`, registered: the definition's name in
    /// upper case, or a fresh name for a set no definition names.
    fn domain_constant(
        &mut self,
        model: &TlaModel,
        domain: &IntDomain,
        at: &Location,
    ) -> Result<String, GenError> {
        let (name, source) = match domain.name() {
            Some(owner) => (
                upper(owner),
                DomainSource {
                    owner: Some(owner.to_owned()),
                    at: definition_at(model, owner),
                },
            ),
            None => (
                self.anonymous_domain(),
                DomainSource {
                    owner: None,
                    at: at.clone(),
                },
            ),
        };
        self.register_domain(&name, source, domain.values().clone())?;
        Ok(name)
    }

    /// `Set` for the subsets of `element`, a set of integers in `0..64`, written at `at`; a
    /// bitset struct for the subsets of a product of integer ranges or of a union.
    fn bits_type(
        &mut self,
        model: &TlaModel,
        element: &TlaType,
        at: &Location,
    ) -> Result<RustType, GenError> {
        let TlaType::Int(domain) = element else {
            return self.subset_type(model, element, at);
        };
        let (Some(lo), Some(hi)) = (domain.lower(), domain.upper()) else {
            return Err(GenError::unsupported(
                "SUBSET of an empty set",
                Some(at.clone()),
            ));
        };
        let _hull = self.note_set(IntRange::new(lo, hi), at)?;
        let _dom = self.domain_constant(model, domain, at)?;
        SetDomain::of(domain.values().iter())
            .map(RustType::Bits)
            .ok_or_else(|| GenError::Internal("a set outside 0..64".to_owned()))
    }

    /// An array for the functions of `function`, whose domain is `0..n`.
    fn array_type(
        &mut self,
        model: &TlaModel,
        function: &FunctionType,
        at: &Location,
    ) -> Result<RustType, GenError> {
        let TlaType::Int(domain) = function.domain() else {
            return Err(GenError::unsupported(
                "a function over other than integers",
                None,
            ));
        };
        if !domain.values().is_zero_based() {
            return Err(GenError::unsupported(
                "a function over other than 0..n",
                None,
            ));
        }
        let len = usize::try_from(domain.values().count())
            .ok()
            .filter(|len| *len <= MOST_LISTED)
            .ok_or_else(|| {
                GenError::unsupported(
                    format!("a function over more than {MOST_LISTED} values"),
                    Some(at.clone()),
                )
            })?;
        let _dom = self.domain_constant(model, domain, at)?;
        let range = self.classify(model, function.range(), at)?;
        Ok(RustType::Array(len, Box::new(range)))
    }

    /// The struct of `record`, defined after its fields' types.
    fn record_type(&mut self, model: &TlaModel, record: &RecordType) -> Result<RustType, GenError> {
        let name = named(record.name(), "a set of records")?;
        self.check_unlike_seq(model, name)?;
        if !self.is_defined(name) {
            let fields = self.fields(model, record.fields())?;
            let sentinel = Self::sentinel(model, record)?;
            let _new = self
                .records
                .insert(name.to_owned(), (record.clone(), sentinel));
            let at = definition_at(model, name);
            self.defs
                .push(TypeDef::new(name, TypeKind::Struct(fields), at));
        }
        Ok(RustType::record(name))
    }

    /// The enum of `union`, defined after the unions its definition joins and its fields' types.
    pub(super) fn union_type(
        &mut self,
        model: &TlaModel,
        union: &UnionType,
    ) -> Result<RustType, GenError> {
        let name = named(union.name(), "a union of tagged records")?;
        self.check_unlike_seq(model, name)?;
        if self.is_defined(name) {
            return Ok(RustType::union(name));
        }
        for part in union_parts(model, name) {
            if let Ok(TlaType::Union(joined)) = model.type_of(&part) {
                let _joined = self.union_type(model, &joined)?;
            }
        }
        if let Some(read) = model.resized_read(name) {
            let _new = self.resized_unions.insert(name.to_owned(), read);
        }
        let at = definition_at(model, name);
        check_variant_names(name, union.variants().iter().map(|v| v.tag()), &at)?;
        let mut variants = Vec::new();
        for variant in union.variants() {
            let fields = self.fields(model, variant.fields())?;
            for (field, typed) in variant.fields().iter().zip(&fields) {
                if let (TlaType::Int(domain), true) = (field.ty(), typed.ty().is_int()) {
                    let key = (variant.tag().to_owned(), field.name().to_owned());
                    let _previous = self.field_values.insert(key, domain.values().clone());
                }
            }
            variants.push(TypeVariant::new(variant.tag(), fields));
        }
        let _typed = self.unions.insert(name.to_owned(), union.clone());
        self.defs
            .push(TypeDef::new(name, TypeKind::Union(variants), at));
        Ok(RustType::union(name))
    }

    /// `fields` with their Rust types.
    fn fields(&mut self, model: &TlaModel, fields: &[Field]) -> Result<Vec<TypeField>, GenError> {
        fields
            .iter()
            .map(|f| {
                Ok(TypeField::new(
                    f.name(),
                    self.classify(model, f.ty(), f.location())?,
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

/// Refuses the strings `texts` of the enum or union `name`, defined at `at`, unless each names a
/// Rust variant and no two name the same one.
fn check_variant_names<'t>(
    name: &str,
    texts: impl Iterator<Item = &'t str>,
    at: &Location,
) -> Result<(), GenError> {
    let mut seen: HashMap<String, &str> = HashMap::new();
    for text in texts {
        let variant = variant_name(text);
        let why = if !is_variant_name(&variant) {
            format!("the string {text:?} of {name}, which names no Rust variant")
        } else if let Some(other) = seen.insert(variant.clone(), text) {
            format!(
                "the strings {other:?} and {text:?} of {name}, which both name the variant {variant}"
            )
        } else {
            continue;
        };
        return Err(GenError::unsupported(why, Some(at.clone())));
    }
    Ok(())
}

/// `name`, or the refusal of an unnamed `what`: a Rust type needs a name.
fn named<'n>(name: Option<&'n str>, what: &str) -> Result<&'n str, GenError> {
    name.ok_or_else(|| GenError::unsupported(format!("{what} that no definition names"), None))
}

/// The constant names the specification's own definitions and constants print as.
fn reserved_names(model: &TlaModel) -> BTreeSet<String> {
    let spec = model.module().spec();
    let defs = spec.defs.iter().filter_map(|def| {
        let standard = spec
            .modules
            .get(def.module.index())
            .is_some_and(|m| m.is_standard);
        (!standard).then(|| upper(def.name.as_str()))
    });
    let constants = spec.constants.iter().map(|c| upper(c.name.as_str()));
    defs.chain(constants).collect()
}

/// Where the definition `name` stands.
pub(super) fn definition_at(model: &TlaModel, name: &str) -> Location {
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
