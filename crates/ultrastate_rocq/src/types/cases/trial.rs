// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::path::{Path, PathBuf};

use ultrastate_tla::{Sampler, TlaModel};

use super::Cases;
use super::chosen::{Chosen, States};
use super::compared::constants;
use super::reachable::{causes, print, reachable};
use super::steps::Steps;
use super::subject::{State, Subject, Truths};
use crate::types::translation::{Translation, module_paths};
use crate::{CaseLimits, RocqError};

impl Cases {
    /// Tries the invariant of `translation`, read from the folder `rocq`, at the configurations
    /// where the assumptions hold: in the initial states, and in the successors of reachable
    /// and changed states that satisfy it.
    ///
    /// # Errors
    /// - a state that breaks the invariant, with the conjuncts, the event and the state before;
    /// - assumptions that hold at no configuration;
    /// - an error of loading a configuration or of evaluating the specification.
    pub fn try_invariant(
        rocq: &Path,
        translation: &Translation,
        limits: &CaseLimits,
    ) -> Result<(), RocqError> {
        let (root, library) = module_paths(rocq, translation.proof())?;
        let names = translation.proof().configurations();
        let configs: Vec<PathBuf> = names.iter().map(|name| rocq.join(name)).collect();
        let mut is_tried = false;
        let models = TlaModel::load_configurations(&root, &library, &configs)?;
        for (name, model) in names.iter().zip(&models) {
            if constants(translation, model)?.1 {
                is_tried = true;
                let trial = Trial::new(translation, model, name)?;
                trial.run(limits)?;
            }
        }
        if is_tried {
            Ok(())
        } else {
            let what = "an invariant to try, as the assumptions hold at no configuration";
            Err(RocqError::new(what, None))
        }
    }
}

/// The invariant at one configuration.
struct Trial<'m> {
    /// The specification, with the invariant as its one property.
    subject: Subject<'m>,
    variables: Vec<String>,
    configuration: &'m str,
}

impl<'m> Trial<'m> {
    fn new(
        translation: &Translation,
        model: &'m TlaModel,
        configuration: &'m str,
    ) -> Result<Self, RocqError> {
        let invariant = translation.proof().invariant().to_owned();
        let variables = translation.variables.iter();
        Ok(Self {
            subject: Subject::read(model, &[invariant])?,
            variables: variables.map(|variable| variable.name.clone()).collect(),
            configuration,
        })
    }

    fn run(&self, limits: &CaseLimits) -> Result<(), RocqError> {
        let subject = &self.subject;
        for state in subject.initial()? {
            let truths = subject.truths(&state)?;
            if !holds(&truths) {
                return Err(self.broken(&truths, "an initial state", &state));
            }
        }
        let mut rng = Sampler::new(limits.seed(), 0);
        let mut steps = Steps::default();
        let found = reachable(subject, &mut steps, limits.states().div_ceil(2), &mut rng)?;
        let states = States::choose(subject, &mut steps, found, limits, &mut rng)?;
        for chosen in states.chosen.iter().filter(|chosen| holds(&chosen.truths)) {
            self.steps_from(chosen, &mut steps)?;
        }
        Ok(())
    }

    /// Refuses a successor of `from` that breaks the invariant.
    fn steps_from(&self, from: &Chosen, steps: &mut Steps) -> Result<(), RocqError> {
        for next in &from.successors {
            let truths = self.subject.truths(next)?;
            if holds(&truths) {
                continue;
            }
            let taken = self.subject.events(&from.state, steps)?;
            let causes = causes(&self.subject, &from.state, steps, &taken)?;
            let tag = causes.get(&print(&self.subject, next)?);
            let event = tag.and_then(|place| self.subject.types.events.get(*place));
            let event = event.map_or("a step", |tagged| tagged.tag.as_str());
            return Err(self.broken(&truths, &format!("{event} from the state"), &from.state));
        }
        Ok(())
    }

    /// The refusal of the invariant, whose conjuncts have the truths `truths` after `event`.
    fn broken(&self, truths: &Truths, event: &str, state: &State) -> RocqError {
        let parts = self
            .subject
            .properties
            .iter()
            .flat_map(|invariant| invariant.conjuncts());
        let holds = truths.conjuncts.iter().flatten();
        let broken = parts.zip(holds).filter(|(_, holds)| !**holds);
        let broken: String = broken
            .map(|(part, _)| format!("\n- {}", part.text()))
            .collect();
        let values = self.variables.iter().zip(state.iter());
        let values: String = values
            .map(|(name, value)| format!("\n  {name} = {value}"))
            .collect();
        let what = format!(
            "an invariant that does not hold at {}, broken by {event}{values}\nin{broken}",
            self.configuration
        );
        RocqError::new(&what, None)
    }
}

/// Whether the invariant, the one property of `truths`, is true.
fn holds(truths: &Truths) -> bool {
    truths.properties.iter().all(|holds| *holds)
}
