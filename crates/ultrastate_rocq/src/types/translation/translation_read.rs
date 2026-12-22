// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::path::{Path, PathBuf};

use ultrastate_tla::{ClusterShape, TlaModule};

use super::Translation;
use super::configured::Configured;
use super::translation_variables::{read_types, read_variables};
use crate::RocqError;
use crate::types::invariant::Invariant;
use crate::types::ir::{Set, Term, Ty, UnionTy};
use crate::types::proof_text::ProofText;
use crate::types::reader::Reader;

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

/// The translation of the specification that `proof` names, in the folder `rocq`.
pub(super) fn read(rocq: &Path, proof: ProofText) -> Result<Translation, RocqError> {
    let module = module(rocq, &proof)?;
    let configured = Configured::read(rocq, &proof, &module)?;
    let shape = ClusterShape::read(&module)?;
    let mut reader = Reader::new(&module, &configured.constants, configured.replaced)?;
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
    reader.add_arrivals()?;
    let step = reader.module.definition("Step");
    let step = step.ok_or_else(|| reader.refuse_def(shape.action(), "a cluster without Step"))?;
    let _step = reader.require(step, &[node.element(), Ty::Union(UnionTy::Event)])?;
    read_types(&mut reader)?;
    let variables = read_variables(&mut reader, &shape)?;
    let assumptions = assumptions(&mut reader)?;
    let mut properties = Vec::new();
    for name in proof.properties() {
        let def = reader.named(name)?;
        properties.push(reader.require(def, &[])?);
    }
    let name_of = |id: usize| {
        reader
            .variables
            .get(id)
            .map(|(name, _)| name.clone())
            .unwrap_or_default()
    };
    let (nodes, net) = (name_of(shape.nodes().index()), name_of(shape.net().index()));
    let schema = reader.schema.clone();
    let invariant = Invariant::read(&mut reader, proof.invariant())?;
    Ok(Translation {
        nodes,
        net,
        address: shape.address().to_owned(),
        node_ids,
        local_events: local_events.clone(),
        assumptions,
        properties,
        variables,
        schema,
        invariant,
        has_facts: rocq.join("Facts.v").is_file(),
        by_hand: by_hand(rocq)?,
        proof,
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
