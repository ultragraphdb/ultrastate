// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::path::{Path, PathBuf};

use tla_tools_resolve::{DefId, VarId};
use ultrastate_tla::{ClusterShape, MachineShape, TlaModule};

use super::configured::Configured;
use super::translation_machine::machine;
use super::translation_variables::{read_types, read_variables};
use super::{Cluster, Translation, Variable};
use crate::RocqError;
use crate::types::invariant::Invariant;
use crate::types::ir::{Set, Term, Ty, UnionTy};
use crate::types::proof_text::ProofText;
use crate::types::reader::Reader;
use crate::types::schema::{Body, Definition, Schema};

/// The module of the invariant in the folder `rocq`, with the modules of the `spec/` beside it.
/// The root module that `proof` names in the folder `rocq`, and the folders of its library.
pub(crate) fn module_paths(
    rocq: &Path,
    proof: &ProofText,
) -> Result<(PathBuf, Vec<PathBuf>), RocqError> {
    let root = rocq.join(format!("{}.tla", proof.module()));
    let mut library = TlaModule::library_of(&root)?;
    let spec: PathBuf = rocq.parent().unwrap_or(Path::new("")).join("spec");
    library.extend([spec.join("lib"), spec]);
    Ok((root, library))
}

fn module(rocq: &Path, proof: &ProofText) -> Result<TlaModule, RocqError> {
    let (root, library) = module_paths(rocq, proof)?;
    Ok(TlaModule::read_with(&root, &library)?)
}

/// What a specification says of its behaviour: that of a cluster, or that of a single machine.
pub(super) struct Behaviour {
    pub(super) cluster: Option<Cluster>,
    /// The state variable of the nodes, or of the state of a machine.
    pub(super) nodes: String,
    /// The constructors of the events that `Next` takes one of beside the messages.
    pub(super) events: Vec<String>,
    pub(super) variables: Vec<Variable>,
}

/// The translation of the specification that `proof` names, in the folder `rocq`.
pub(super) fn read(rocq: &Path, proof: ProofText) -> Result<Translation, RocqError> {
    let module = module(rocq, &proof)?;
    let configured = Configured::read(rocq, &proof, &module)?;
    let (constants, replaced) = (configured.constants, configured.replaced);
    let (mut reader, behaviour) = if MachineShape::is_in(&module) {
        let shape = MachineShape::read(&module)?;
        let mut reader = Reader::new(&module, &constants, replaced)?;
        let machine = machine(&mut reader, &shape)?;
        (reader, machine)
    } else {
        let shape = ClusterShape::read(&module)?;
        let mut reader = Reader::new(&module, &constants, replaced)?;
        let cluster = cluster(&mut reader, &shape)?;
        (reader, cluster)
    };
    let assumptions = assumptions(&mut reader)?;
    let properties = properties(&mut reader, &proof)?;
    let schema = reader.schema.clone();
    let invariant = Invariant::read(&mut reader, proof.invariant())?;
    Ok(Translation {
        nodes: behaviour.nodes,
        cluster: behaviour.cluster,
        local_events: behaviour.events,
        assumptions,
        properties,
        variables: behaviour.variables,
        schema,
        invariant,
        has_facts: rocq.join("Facts.v").is_file(),
        by_hand: by_hand(rocq)?,
        proof,
    })
}

/// Reads the cluster of the shape `shape`.
fn cluster(reader: &mut Reader<'_>, shape: &ClusterShape<'_>) -> Result<Behaviour, RocqError> {
    reader.events = Some(shape.local_events());
    let node_ids = reader.domain(shape.node_ids())?;
    let node = reader.domain(reader.named("Node")?)?;
    let message = reader.domain(reader.named("Message")?)?;
    let local = reader.domain(shape.local_events())?;
    let (Set::Record(_), Set::Cases(UnionTy::Message, _), Set::Cases(UnionTy::Event, local_events)) =
        (&node, &message, &local)
    else {
        let what = "a Node that is no record set, or a Message or LocalEvent that is no union of record sets";
        return Err(reader.refuse_def(shape.next(), what));
    };
    if !matches!(node_ids, Set::Members(..)) {
        let what = "nodes whose identities are no 0..(k - 1)";
        return Err(reader.refuse_def(shape.node_ids(), what));
    }
    check_address(reader, shape)?;
    reader.add_arrivals()?;
    let step = reader.module.definition("Step");
    let step = step.ok_or_else(|| reader.refuse_def(shape.action(), "a cluster without Step"))?;
    check_step(reader, step, &node)?;
    read_types(reader)?;
    check_types(reader, shape, &node_ids)?;
    reader.is_in_action = true;
    let variables = read_variables(reader, shape)?;
    reader.is_in_action = false;
    Ok(Behaviour {
        nodes: variable_name(reader, shape.nodes()),
        cluster: Some(Cluster {
            net: variable_name(reader, shape.net()),
            address: shape.address().to_owned(),
            node_ids,
        }),
        events: local_events.clone(),
        variables,
    })
}

/// The Rocq name of the state variable `id`.
pub(super) fn variable_name(reader: &Reader<'_>, id: VarId) -> String {
    let variable = reader.variables.get(id.index());
    variable.map(|(name, _)| name.clone()).unwrap_or_default()
}

/// Reads `Step`, the definition `step`, on an element of `node` and an event, and refuses one
/// that gives another value than the next node with the messages sent.
pub(super) fn check_step(
    reader: &mut Reader<'_>,
    step: DefId,
    node: &Set,
) -> Result<(), RocqError> {
    let read = reader.require(step, &[node.element(), Ty::Union(UnionTy::Event)])?;
    if read_as(reader, &read).is_some_and(|known| known.result == Ty::Out) {
        return Ok(());
    }
    Err(reader.refuse_def(step, "a Step that gives no [node |-> ..., out |-> ...]"))
}

/// The definition that `name` stands for in Rocq.
fn read_as<'r>(reader: &'r Reader<'_>, name: &str) -> Option<&'r Definition> {
    reader
        .schema
        .definitions
        .iter()
        .find(|known| known.name == name)
}

/// The Rocq names of the properties of `proof.txt`, each a truth value of the state that the
/// executable form decides.
fn properties(reader: &mut Reader<'_>, proof: &ProofText) -> Result<Vec<String>, RocqError> {
    let mut properties = Vec::new();
    for name in proof.properties() {
        let def = reader.named(name)?;
        let read = reader.require(def, &[])?;
        if !read_as(reader, &read).is_some_and(|known| known.of_state && known.result == Ty::Bool) {
            let what = format!("the property {name}, which is no truth value of the state");
            return Err(reader.refuse_def(def, &what));
        }
        if let Some(what) = undecided(&reader.schema, &read) {
            let what = format!("the property {name}, which holds {what}");
            return Err(reader.refuse_def(def, &what));
        }
        properties.push(read);
    }
    Ok(properties)
}

/// Refuses a message without the field that names its addressee, or with one that holds no
/// integer.
fn check_address(reader: &Reader<'_>, shape: &ClusterShape<'_>) -> Result<(), RocqError> {
    for message in reader.schema.of(UnionTy::Message) {
        let field = message
            .fields
            .iter()
            .find(|(name, _)| name == shape.address());
        if !field.is_some_and(|(_, set)| set.element() == Ty::Int) {
            let what = format!(
                "the message {}, whose field {} is missing or holds no integer",
                message.tag,
                shape.address()
            );
            return Err(reader.refuse_def(reader.named("Message")?, &what));
        }
    }
    Ok(())
}

/// Refuses a variable of the nodes other than a function from their identities to `Node`, and
/// a network other than a set of messages.
fn check_types(reader: &Reader<'_>, shape: &ClusterShape<'_>, ids: &Set) -> Result<(), RocqError> {
    let of = |var: VarId| reader.variables.get(var.index()).map(|(_, ty)| ty);
    let is_nodes = matches!(of(shape.nodes()),
        Some(Ty::Fun(domain, to)) if domain.alike(ids) && **to == Ty::Record("Node".to_owned()));
    let messages = Ty::SetOf(Box::new(Ty::Union(UnionTy::Message)));
    if !is_nodes || of(shape.net()) != Some(&messages) {
        let what =
            "a TypeOK whose nodes are no [Nodes -> Node] or whose network is no set of Message";
        return Err(reader.refuse_def(reader.named("TypeOK")?, what));
    }
    Ok(())
}

/// What the definition `name` over the state, or one over the state that it uses, holds that
/// the executable form computes but no proof shows it to decide.
fn undecided(schema: &Schema, name: &str) -> Option<&'static str> {
    let definition = schema.definitions.iter().find(|known| known.name == name)?;
    let mut found = None;
    let mut look = |term: &Term| found = found.or_else(|| undecided_term(schema, term));
    match &definition.body {
        Body::Term(term) => look(term),
        Body::Set(_, set) => set.each(&mut look),
    }
    found
}

fn undecided_term(schema: &Schema, term: &Term) -> Option<&'static str> {
    let mut found = None;
    term.each(&mut |inner| found = found.or_else(|| undecided_term(schema, inner)));
    found.or(match term {
        Term::AllOf(..) | Term::ExistsOf(..) => Some("a quantifier over messages or tuples"),
        Term::All(_, set, _) | Term::Exists(_, set, _)
            if matches!(**set, Set::Enum(_) | Set::Booleans) =>
        {
            Some("a quantifier over the strings of a set or over BOOLEAN")
        }
        Term::OfState(called, _) => undecided(schema, called),
        Term::All(..)
        | Term::Exists(..)
        | Term::Int(_)
        | Term::Bool(_)
        | Term::Str(_)
        | Term::LetRef(_)
        | Term::Let(..)
        | Term::Call(..)
        | Term::Var(_)
        | Term::Arith(..)
        | Term::Neg(_)
        | Term::Lt(..)
        | Term::Le(..)
        | Term::Eq(..)
        | Term::Not(_)
        | Term::And(_)
        | Term::Or(_)
        | Term::Implies(..)
        | Term::If(..)
        | Term::Match(..)
        | Term::Field(..)
        | Term::Name(_)
        | Term::Make(..)
        | Term::Tagged(..)
        | Term::OfMessage(_)
        | Term::Index(..)
        | Term::Lambda(..)
        | Term::Update(..)
        | Term::Characteristic(_)
        | Term::In(..)
        | Term::Subset(..)
        | Term::Choose(..)
        | Term::Card(..)
        | Term::Majority(..)
        | Term::Sequence(_)
        | Term::Len(_)
        | Term::Concat(..)
        | Term::At(..)
        | Term::SequenceOf(..)
        | Term::Tuple(_)
        | Term::Component(..) => None,
    })
}

/// The stems of the files in the folder `hand/` of `rocq`, in order; none without the folder.
fn by_hand(rocq: &Path) -> Result<Vec<String>, RocqError> {
    let folder = rocq.join("hand");
    if !folder.is_dir() {
        return Ok(Vec::new());
    }
    let refuse =
        |error: std::io::Error| RocqError::new(&format!("{}: {error}", folder.display()), None);
    let mut names = Vec::new();
    for entry in std::fs::read_dir(&folder).map_err(refuse)? {
        let path = entry.map_err(refuse)?.path();
        let stem = path.file_stem().and_then(|stem| stem.to_str());
        if let (Some(stem), Some("v")) = (stem, path.extension().and_then(|end| end.to_str())) {
            names.push(stem.to_owned());
        } else {
            let what = format!("{}, which is no file of a lemma", path.display());
            return Err(RocqError::new(&what, None));
        }
    }
    names.sort();
    Ok(names)
}

/// The conjuncts of the `ASSUME`s of the modules.
fn assumptions(reader: &mut Reader<'_>) -> Result<Vec<Term>, RocqError> {
    let mut all = Vec::new();
    for def in reader.module.spec().assumptions.clone() {
        let term = reader.closed(def)?;
        if let Term::And(items) = term {
            all.extend(items);
        } else {
            all.push(term);
        }
    }
    Ok(all)
}
