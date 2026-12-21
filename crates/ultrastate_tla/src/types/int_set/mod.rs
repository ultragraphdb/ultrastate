// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

mod int_set_from;

use tla_tools_value::Value;

/// A finite set of integers, held as its runs of consecutive values: `0..=3` is one run, and
/// `{0, 1, 5}` two. An interval takes the same space whatever its size, and two equal sets have
/// the same runs.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct IntSet {
    /// Each run's least and greatest value, ascending, with a gap before the next.
    runs: Vec<(i64, i64)>,
}

impl IntSet {
    /// The integers of `lo..=hi`; none when `lo > hi`.
    #[must_use]
    pub fn interval(lo: i64, hi: i64) -> Self {
        Self {
            runs: if lo <= hi { vec![(lo, hi)] } else { Vec::new() },
        }
    }

    /// The elements of the set `value`, an interval from its bounds alone; `None` when one is not
    /// an integer.
    ///
    /// # Errors
    /// `tla-rs`'s message when `value` is not a set it can enumerate.
    pub fn of_value(value: &Value) -> Result<Option<Self>, String> {
        if let Value::Interval(lo, hi) = value {
            return Ok(Some(Self::interval(i64::from(*lo), i64::from(*hi))));
        }
        let elements = value.elements().map_err(|error| error.0)?;
        let integers = elements.iter().map(|x| x.as_int().map(i64::from));
        Ok(integers.collect())
    }

    /// The integers of `self` and of `other`.
    #[must_use]
    pub fn union(&self, other: &Self) -> Self {
        let runs = self.runs.iter().chain(&other.runs).copied().collect();
        Self::joined(runs)
    }

    /// The integers both `self` and `other` hold.
    #[must_use]
    pub fn intersection(&self, other: &Self) -> Self {
        let common = (self.runs.iter())
            .flat_map(|a| other.runs.iter().map(move |b| (a.0.max(b.0), a.1.min(b.1))))
            .filter(|(lo, hi)| lo <= hi);
        Self {
            runs: common.collect(),
        }
    }

    /// Whether `value` is one of them.
    #[must_use]
    pub fn contains(&self, value: i64) -> bool {
        self.contains_all(&Self::interval(value, value))
    }

    /// Whether every integer of `other` is one of them.
    #[must_use]
    pub fn contains_all(&self, other: &Self) -> bool {
        (other.runs.iter()).all(|(lo, hi)| self.runs.iter().any(|run| run.0 <= *lo && *hi <= run.1))
    }

    /// The least integer; `None` for the empty set.
    #[must_use]
    pub fn first(&self) -> Option<i64> {
        self.runs.first().map(|run| run.0)
    }

    /// The greatest integer; `None` for the empty set.
    #[must_use]
    pub fn last(&self) -> Option<i64> {
        self.runs.last().map(|run| run.1)
    }

    /// The number of integers.
    #[must_use]
    pub fn count(&self) -> u128 {
        let sizes = self
            .runs
            .iter()
            .map(|(lo, hi)| u128::from(hi.abs_diff(*lo)) + 1);
        sizes.sum()
    }

    /// The integer at position `index` in ascending order, from 0; `None` from
    /// [`IntSet::count`] on.
    #[must_use]
    pub fn nth(&self, index: u128) -> Option<i64> {
        let mut rest = index;
        for (lo, hi) in &self.runs {
            let size = u128::from(hi.abs_diff(*lo)) + 1;
            if rest < size {
                return lo.checked_add_unsigned(u64::try_from(rest).ok()?);
            }
            rest -= size;
        }
        None
    }

    /// Whether there is none.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.runs.is_empty()
    }

    /// The least and greatest integer when every integer between them is one of them; `None`
    /// for a set with a gap and for the empty set.
    #[must_use]
    pub fn span(&self) -> Option<(i64, i64)> {
        match self.runs.as_slice() {
            [run] => Some(*run),
            _ => None,
        }
    }

    /// Whether they are `0..n` for some `n`; true for the empty set.
    #[must_use]
    pub fn is_zero_based(&self) -> bool {
        self.is_empty() || self.span().is_some_and(|(lo, _)| lo == 0)
    }

    /// The least and greatest value of each run of consecutive integers, ascending.
    #[must_use]
    pub fn runs(&self) -> &[(i64, i64)] {
        &self.runs
    }

    /// The integers, ascending. An interval yields each one: a caller that keeps them checks
    /// [`IntSet::count`] first.
    pub fn iter(&self) -> impl Iterator<Item = i64> + '_ {
        self.runs.iter().flat_map(|(lo, hi)| *lo..=*hi)
    }

    /// The set of the integers of `runs`, which may overlap or touch, in any order.
    fn joined(mut runs: Vec<(i64, i64)>) -> Self {
        runs.sort_unstable();
        let mut all: Vec<(i64, i64)> = Vec::new();
        for (lo, hi) in runs {
            match all.last_mut() {
                Some(last) if lo <= last.1.saturating_add(1) => last.1 = last.1.max(hi),
                _ => all.push((lo, hi)),
            }
        }
        Self { runs: all }
    }
}
