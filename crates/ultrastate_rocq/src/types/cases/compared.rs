// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use ultrastate_tla::{Sampler, TlaModel, TlaType, Value};

use super::case_counts::CaseCounts;
use super::changed::Changer;
use super::chosen::States;
use super::coverage::Coverage;
use super::pairs::Pairs;
use super::reachable::reachable;
use super::steps::Steps;
use super::subject::Subject;
use super::text::Writer;
use super::written::Written;
use crate::types::translation::Translation;
use crate::{CaseLimits, RocqError};

/// The nodes whose equality with changed copies of themselves is compared.
const EQUAL_NODES: usize = 8;

/// The cases of one configuration: the files' names and texts, and their numbers.
pub(super) struct Compared {
    pub(super) files: Vec<(String, String)>,
    pub(super) counts: CaseCounts,
}

/// What `tla-rs` computes at the configuration `configuration` of `model`, written as cases of
/// files whose names begin with `stem`, and added to `coverage`.
pub(super) fn compared(
    translation: &Translation,
    model: &TlaModel,
    (configuration, stem): (&str, &str),
    limits: &CaseLimits,
    coverage: &mut Coverage,
) -> Result<Compared, RocqError> {
    let subject = Subject::read(model, translation.proof().properties())?;
    let mut rng = Sampler::new(limits.seed(), 0);
    let mut steps = Steps::default();
    let mut init_nodes = Vec::new();
    for id in &subject.node_ids {
        let node = subject.oracle.init_node(id)?;
        let _place = steps.nodes.place(&node)?;
        init_nodes.push((id.clone(), node));
    }
    let initial = subject.initial()?;
    let found = reachable(&subject, &mut steps, limits.states().div_ceil(2), &mut rng)?;
    let states = States::choose(&subject, &mut steps, found, limits, &mut rng)?;
    let pairs = Pairs::choose(&subject, &mut steps, limits, &mut rng)?;
    let equal = equal_nodes(&subject, &steps, &mut rng)?;
    let (constants, is_assumed) = constants(translation, model)?;
    let names = translation.proof().properties();
    covered(&subject, &steps, (&pairs, &states), names, coverage)?;
    for (name, value) in &constants {
        let _new = coverage
            .constants
            .entry(name.clone())
            .or_default()
            .insert(value.clone());
    }
    coverage.is_assumed |= is_assumed;
    let instance = constants.iter().map(|(_, value)| value.as_str());
    let mut written = Written {
        writer: Writer::new(translation, &subject.types, &steps.nodes)?,
        stem: stem.to_owned(),
        configuration: configuration.to_owned(),
        constants: format!("mkConstants {}", instance.collect::<Vec<_>>().join(" ")),
        files: Vec::new(),
    };
    written.start(&init_nodes, &equal, &initial, is_assumed)?;
    written.steps(&pairs.chosen, &steps)?;
    written.states(&states.chosen)?;
    let count = |n: usize| u64::try_from(n).unwrap_or(u64::MAX);
    let compared = vec![
        ("InitNode", count(init_nodes.len())),
        ("node equality", count(equal.len())),
        ("Init", 1),
        ("assumptions", 1),
        ("Step", count(pairs.chosen.len())),
        ("Next", count(states.chosen.len())),
        (
            "properties",
            count(states.chosen.len() * translation.properties.len()),
        ),
    ];
    let left_out = pairs
        .total
        .map(|total| total.saturating_sub(pairs.chosen.len() as u128));
    let undefined = states.undefined + pairs.undefined;
    Ok(Compared {
        files: written.files,
        counts: CaseCounts::new(configuration, compared, left_out, undefined),
    })
}

/// Adds to `coverage` what `pairs` and `states` show.
fn covered(
    subject: &Subject<'_>,
    steps: &Steps,
    (pairs, states): (&Pairs, &States),
    names: &[String],
    coverage: &mut Coverage,
) -> Result<(), RocqError> {
    let tags = &subject.types.events;
    let tag_of = |place: usize| tags.get(place).map(|tagged| tagged.tag.as_str());
    for pair in &pairs.chosen {
        let taken = steps.outcome(*pair)?.is_taken();
        coverage.arm(tag_of(steps.tag(pair.1)?).unwrap_or_default(), taken);
    }
    for chosen in &states.chosen {
        for (places, is_enabled) in [(&chosen.enabled, true), (&chosen.disabled, false)] {
            for place in places {
                coverage.action(tag_of(*place).unwrap_or_default(), is_enabled);
            }
        }
        coverage.shown.add(&chosen.truths);
    }
    if coverage.properties.is_empty() {
        coverage.properties = (subject.properties.iter())
            .zip(names)
            .map(|(property, name)| {
                let parts = property
                    .conjuncts()
                    .iter()
                    .map(|part| part.text().to_owned());
                (name.clone(), parts.collect())
            })
            .collect();
    }
    Ok(())
}

/// Each of the first nodes met, equal to itself, and unequal to a copy of it with one field
/// changed, for each field.
fn equal_nodes(
    subject: &Subject<'_>,
    steps: &Steps,
    rng: &mut Sampler,
) -> Result<Vec<(Value, Value, bool)>, RocqError> {
    let mut equal = Vec::new();
    let TlaType::Record(record) = &subject.types.node else {
        return Ok(equal);
    };
    for place in 0..steps.nodes.len().min(EQUAL_NODES) {
        let node = steps.nodes.value(place)?;
        equal.push((node.clone(), node.clone(), true));
        for field in record.fields() {
            let mut changer = Changer {
                types: &subject.types,
                rng,
            };
            if let Some(other) = changer.changed_field(node, field.name(), field.ty())? {
                equal.push((node.clone(), other, false));
            }
        }
    }
    Ok(equal)
}

/// The value of each constant at the configuration of `model`, as Rocq writes it, with its
/// name, in the order of the fields of `Constants`; and whether the assumptions hold.
pub(super) fn constants(
    translation: &Translation,
    model: &TlaModel,
) -> Result<(Vec<(String, String)>, bool), RocqError> {
    let spec = model.module().spec();
    let mut values = Vec::new();
    for constant in &spec.constants {
        let name = constant.name.as_str();
        let given = model.constant(name).map(|given| given.value().trim());
        let value = match given {
            Some("TRUE") => "true".to_owned(),
            Some("FALSE") => "false".to_owned(),
            Some(number) if number.parse::<i64>().is_ok_and(|n| n < 0) => format!("({number})"),
            Some(number) if number.parse::<i64>().is_ok() => number.to_owned(),
            Some(_) | None => {
                let what = format!("the constant {name}, which the configuration gives no number");
                return Err(RocqError::new(&what, None));
            }
        };
        values.push((name.to_owned(), value));
    }
    if values.len() != translation.schema.constants.len() {
        return Err(RocqError::new(
            "a model with other constants than the translation",
            None,
        ));
    }
    let mut is_assumed = true;
    for def in &spec.assumptions {
        let value = model
            .eval_definition(*def)
            .map_err(|what| RocqError::new(&what, None))?;
        is_assumed &= value.as_bool() == Some(true);
    }
    Ok((values, is_assumed))
}
