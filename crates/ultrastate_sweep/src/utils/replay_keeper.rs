// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The walk's world brought back by replay.

use crate::traits::Keeper;
use crate::utils::replay::replay_to;
use crate::utils::replay_copy::ReplayCopy;
use crate::utils::world_fns::digest_of;
use crate::{Chooser, ExploreError, Kept, Scenario};

/// The walk's world on the heap: a copy is the answers and the steps that
/// lead to it, its digest and its chooser; it is put back by building a
/// fresh world, running those steps with those answers, checking that it
/// reached the digest, and giving it that chooser. For a world that can
/// neither be kept in the arena nor cloned, such as one that holds memory
/// its C code allocates.
pub(crate) struct ReplayKeeper<S: Scenario> {
    world: S::World,
}

impl<S: Scenario> Keeper<S> for ReplayKeeper<S> {
    type Copy = ReplayCopy;

    fn build(scenario: &S) -> Result<Self, ExploreError> {
        let world = scenario.build(Chooser::scripted(scenario.bounds().branching()));
        Ok(Self { world })
    }

    fn world(&self) -> &S::World {
        &self.world
    }

    fn with<R>(&mut self, f: impl FnOnce(&mut S::World) -> R) -> R {
        f(&mut self.world)
    }

    fn take(
        &self,
        scenario: &S,
        reuse: Option<ReplayCopy>,
        answers: &[u16],
        steps: u32,
    ) -> ReplayCopy {
        let chooser = scenario.chooser(&self.world);
        let quiet = digest_of(scenario, &self.world);
        match reuse {
            Some(mut copy) => {
                copy.answers.clear();
                copy.answers.extend_from_slice(answers);
                copy.steps = steps;
                copy.quiet = quiet;
                copy.chooser.clone_from(chooser);
                copy
            }
            None => ReplayCopy {
                answers: answers.to_vec(),
                steps,
                quiet,
                chooser: chooser.clone(),
            },
        }
    }

    fn put(&mut self, scenario: &S, copy: &ReplayCopy) -> Result<(), String> {
        let mut world = replay_to(scenario, &copy.answers, copy.steps)?;
        let digest = digest_of(scenario, &world);
        if digest != copy.quiet {
            return Err(format!(
                "it reached the digest {digest:#x}, not {:#x}",
                copy.quiet
            ));
        }
        scenario.chooser_mut(&mut world).clone_from(&copy.chooser);
        self.world = world;
        Ok(())
    }

    fn kept() -> Kept {
        Kept::ByReplay
    }
}
