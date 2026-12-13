// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

mod subset_check_mode;
mod subset_check_tags;
mod subset_check_walk;

use crate::{Refusal, SubsetError, TlaModule};
use subset_check_mode::Mode;
use subset_check_walk::Walk;

/// The constructs of a module outside `TLA-core`, each with where it stands.
///
/// A node specification defines `Node`, `Event`, `Step` and `InitNode` and declares no state
/// variable; a cluster specification defines `Init`, `Next` and `TypeOK`. The check walks every
/// definition those reach, outside `tla-rs`'s standard modules, and refuses unbounded domains,
/// duplicate tags, `ENABLED`, temporal operators, recursion, unbounded quantifiers and `CHOOSE`,
/// operator parameters, the standard operators that are not pure functions, such as
/// `RandomElement` and `JavaTime`, a `BSeq` other than `BoundedSeq`'s or with a capacity that
/// is not a constant, and in a node specification primed variables and `UNCHANGED`. A node
/// specification's walk includes `NodeOut`, the type of the step's result, if it defines one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SubsetCheck {
    refusals: Vec<SubsetError>,
}

impl SubsetCheck {
    /// The check of the node specification `module`.
    #[must_use]
    pub fn node(module: &TlaModule) -> Self {
        let mut walk = Walk::new(module, Mode::Node);
        for declaration in &module.spec().variables {
            let refusal = Refusal::StateVariable(declaration.name.as_str().to_owned());
            let location = module.location(declaration.module, declaration.span.start);
            walk.refuse(refusal, Some(location));
        }
        walk.roots(
            &["Node", "Event", "Step", "InitNode"],
            &["Message", "NodeOut"],
        );
        let mut refusals = walk.into_refusals();
        refusals.extend(subset_check_tags::duplicate_tags(
            module,
            &["Event", "Message"],
        ));
        Self { refusals }
    }

    /// The check of `Step` in the node specification `module` and of what it reaches, without
    /// requiring the other definitions of a node specification or refusing state variables:
    /// the part the obligations evaluate. A module without `Step` passes.
    pub(crate) fn step(module: &TlaModule) -> Self {
        let mut walk = Walk::new(module, Mode::Node);
        walk.roots(&[], &["Step"]);
        Self {
            refusals: walk.into_refusals(),
        }
    }

    /// The check of the cluster specification `module`.
    #[must_use]
    pub fn cluster(module: &TlaModule) -> Self {
        let mut walk = Walk::new(module, Mode::Cluster);
        walk.roots(&["Init", "Next", "TypeOK"], &[]);
        Self {
            refusals: walk.into_refusals(),
        }
    }

    /// The refusals, in the order the walk met them.
    #[must_use]
    pub fn refusals(&self) -> &[SubsetError] {
        &self.refusals
    }

    /// Whether the module is in `TLA-core`.
    #[must_use]
    pub fn is_accepted(&self) -> bool {
        self.refusals.is_empty()
    }
}
