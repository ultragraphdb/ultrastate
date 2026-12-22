// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Writing the text of a Rocq proof's record.

use std::collections::BTreeMap;

use crate::types::crate_receipt::Key;
use crate::types::rocq_text::RocqText;
use crate::{NamedLine, ReceiptError, Record, RocqClaim, RocqSource, RocqSubject};

/// What the record of a translated specification says of its claims.
const OF_TLA: &str = "The specification is written in TLA+, and the Rocq text is its translation. The comparison shows \
that the two agree on the cases it counts, at the constants of the configurations it names, and \
claims nothing for other cases.";
/// What the record of a specification written in Rocq says of its claims.
const OF_ROCQ: &str =
    "The specification is the Rocq text. No TLA+ specification was compared. The theorem \
rests on `Witness.v` too, which shows that some constants satisfy the assumptions and that a state \
other than an initial one is reachable.";

impl RocqText {
    /// What the claims prove about `source`, as one sentence.
    pub(crate) fn summary(&self, source: RocqSource) -> String {
        let lemmas = self
            .claims()
            .iter()
            .filter(|claim| matches!(claim.subject(), RocqSubject::Lemma { .. }))
            .count();
        let lemmas = match lemmas {
            1 => "1 lemma".to_owned(),
            _ => format!("{lemmas} lemmas"),
        };
        let theorem = self.theorem().map_or_else(
            || "no theorem".to_owned(),
            |name| format!("the theorem `{name}`"),
        );
        let compared = match (source, self.comparison()) {
            (RocqSource::Rocq, _) => {
                "the specification is the Rocq text, no TLA+ was compared".into()
            }
            (RocqSource::Tla, None) => "no comparison with the TLA+ specification".to_owned(),
            (RocqSource::Tla, Some(cases)) => {
                let count: u64 = cases
                    .iter()
                    .fold(0, |sum, (_, each)| sum.saturating_add(*each));
                format!("the translation agrees with the TLA+ specification on {count} cases")
            }
        };
        let proved = if self.proved(source) {
            "proved"
        } else {
            "not proved"
        };
        format!("{proved}: {theorem}, {lemmas}; {compared}")
    }

    /// The whole record of the proof of the specification `title`, which is about `source`,
    /// sealed. It names the `shared` things and those its claims rest on, each once.
    pub(crate) fn sealed(
        &self,
        title: &str,
        source: RocqSource,
        shared: &BTreeMap<Key, String>,
    ) -> Result<String, ReceiptError> {
        let mut sources = shared.clone();
        for key in self.claims.iter().flat_map(RocqClaim::rests_on) {
            if let Some(value) = self.named.get(key) {
                let _known = sources.insert(key.clone(), value.clone());
            }
        }
        let sources: String = sources
            .into_iter()
            .map(|((kind, name), value)| format!("{}\n", NamedLine::new(kind, name, value)))
            .collect();
        let claims: String = self
            .claims
            .iter()
            .map(|claim| format!("{claim}\n"))
            .collect();
        let summary = self.summary(source);
        let (of_source, also) = match source {
            RocqSource::Tla => (OF_TLA, "the comparison also on the version of `tla-rs`"),
            RocqSource::Rocq => (OF_ROCQ, "the theorem also on `proof.txt`"),
        };
        Record::seal(&format!(
            "# Rocq proof record of `{title}`\n\n\
             The Rocq gate writes this file again after each claim that Rocq accepts. \
             `ultrastate_receipts check` compares it with the checkout.\n\n\
             ## Claims\n\n\
             {summary}.\n\n\
             {of_source}\n\n\
             Rocq accepted each claim closed, or resting on listed axioms alone. A claim rests on \
             the files it names, every file of the shared library, the version of Rocq, the listed \
             axioms and the list of refused errors; {also}. It is known while none of them changes.\n\n\
             {claims}\n\
             ## Sources\n\n\
             {sources}\n"
        ))
    }
}
