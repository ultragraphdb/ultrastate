// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::collections::BTreeSet;

use tla_tools_resolve::{Expr, Spec};

use crate::types::read_analyzer::ReadAnalyzer;
use crate::types::read_source::ReadSource;
use crate::{RecordType, TlaModel};

/// The fields of `Step`'s `s` an expression of `Step` reads.
///
/// The analysis is conservative: a construct it cannot follow counts as a read of `s` whole.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct ReadSet {
    /// The fields read, by name.
    pub fields: BTreeSet<String>,
    /// Whether `s` is read whole, so that every field counts as read.
    pub whole: bool,
    /// Whether the expression's value is `s`, or a record holding it, passed through unread.
    pub passes: bool,
}

impl ReadSet {
    /// The fields of `s`, a record of `node`, that `expr`, written in the body of `Step(s, e)`
    /// of `spec`, reads. Operator calls are followed into their bodies, or into the
    /// definitions `model`'s configuration replaces them with.
    ///
    /// These uses of `s` are no read: `s` passed whole to an operator, kept by `EXCEPT`, or
    /// placed in a record. A field `EXCEPT` updates only in part is no read when every level
    /// the path passes through is a function, a tuple or a record without a sentinel, whose
    /// membership in its type holds part by part.
    pub(crate) fn of(spec: &Spec, model: &TlaModel, node: &RecordType, expr: &Expr) -> Self {
        let mut analyzer = ReadAnalyzer::new(spec, model, node);
        let src = analyzer.top(expr);
        let mut reads = analyzer.into_reads();
        reads.passes = matches!(src, ReadSource::Node | ReadSource::Holds);
        reads
    }

    /// The positions among `names`, a record's field names in order, of the fields read: every
    /// position when `s` is read whole.
    pub(crate) fn support<'n>(&self, names: impl Iterator<Item = &'n str>) -> Vec<usize> {
        names
            .enumerate()
            .filter(|(_, name)| self.whole || self.fields.contains(*name))
            .map(|(position, _)| position)
            .collect()
    }

    /// The union of `self` and `other`, which passes through when either does.
    pub(crate) fn union(mut self, other: Self) -> Self {
        self.fields.extend(other.fields);
        self.whole |= other.whole;
        self.passes |= other.passes;
        self
    }
}
