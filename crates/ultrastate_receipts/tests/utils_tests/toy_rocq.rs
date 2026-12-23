// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The toy checkout with Rocq proofs: a shared library, the proof of `toy` as a translation of
//! its TLA+ specification, and the proof of `counter`, whose specification is written in Rocq.

use ultrastate_receipts::{Command, Kind, RocqClaim, RocqProof, RocqRecord, Status};

use super::ToyCheckout;

/// The record of the translated specification.
pub const ROCQ_RECORD: &str = "examples/toy/rocq/rocq.receipt.md";
/// The record of the specification written in Rocq.
pub const COUNTER_RECORD: &str = "examples/counter/rocq/rocq.receipt.md";
/// The folder of the translated specification's proof.
pub const ROCQ: &str = "examples/toy/rocq";

const FILES: [(&str, &str); 18] = [
    ("rocq-version", "9.3.1\n"),
    ("rocq-axioms.txt", "# none\n"),
    ("conformance/refused/rocq.txt", "case\toutcome\n"),
    ("rocq/lib/Ranges.v", "(* ranges *)\n"),
    ("rocq/lib/more/Majority.v", "(* majorities *)\n"),
    ("rocq/lib/README.md", "no Rocq\n"),
    (
        "examples/toy/rocq/ToyInvariant.tla",
        "---- MODULE ToyInvariant ----\nEXTENDS Toy\n====\n",
    ),
    ("examples/toy/rocq/proof.txt", "invariant Inv\n"),
    ("examples/toy/rocq/out/Spec.v", "(* spec *)\n"),
    ("examples/toy/rocq/out/Exec.v", "(* exec *)\n"),
    ("examples/toy/rocq/out/Tactic.v", "(* tactic *)\n"),
    ("examples/toy/rocq/out/inv/A.v", "(* A *)\n"),
    ("examples/toy/rocq/out/inv/B.v", "(* B *)\n"),
    ("examples/toy/rocq/out/attempt1/A_Tick.v", "(* A by A *)\n"),
    (
        "examples/toy/rocq/out/attempt2/B_Tick.v",
        "(* B by A and B *)\n",
    ),
    ("examples/toy/rocq/out/Safety.v", "(* safety *)\n"),
    (
        "examples/counter/rocq/proof.txt",
        "source rocq\nproperty Bounded\n",
    ),
    ("examples/counter/rocq/Spec.v", "(* a counter *)\n"),
];

/// The names as owned text.
fn names(names: &[&str]) -> Vec<String> {
    names.iter().map(|name| (*name).to_owned()).collect()
}

/// The checkout with its proofs.
pub struct ToyRocq {
    /// The checkout.
    pub checkout: ToyCheckout,
}

impl ToyRocq {
    /// The checkout's inputs, and no Rocq record.
    pub fn inputs() -> Self {
        let checkout = ToyCheckout::new();
        for (path, text) in FILES {
            let _file = checkout.put(path, text);
        }
        let _safety = checkout.put("examples/counter/rocq/Safety.v", "(* bounded *)\n");
        let _lemma = checkout.put("examples/counter/rocq/hand/Step_ok.v", "(* a step *)\n");
        Self { checkout }
    }

    /// The checkout with every claim of both proofs recorded.
    pub fn new() -> Self {
        let toy = Self::inputs();
        let mut record = toy.open();
        for claim in Self::claims() {
            let pending = record.pending(claim).unwrap();
            record.accept(pending).unwrap();
        }
        let mut counter = RocqRecord::open(toy.counter()).unwrap();
        for claim in Self::counter_claims() {
            let pending = counter.pending(claim).unwrap();
            counter.accept(pending).unwrap();
        }
        toy
    }

    /// The translated specification's comparison.
    pub fn comparison() -> RocqClaim {
        let cases = vec![("InitNode".to_owned(), 3), ("Step".to_owned(), 1200)];
        let files = [
            (Kind::Configuration, "MCToy.cfg".to_owned()),
            (Kind::Module, "Toy.tla".to_owned()),
            (Kind::Module, "Lib.tla".to_owned()),
            (Kind::Proof, "ToyInvariant.tla".to_owned()),
        ];
        RocqClaim::comparison(cases, files).unwrap()
    }

    /// The lemma whose first attempt proves it, from its own conjunct.
    pub fn lemma_a() -> RocqClaim {
        let files = names(&["out/Spec.v", "out/Tactic.v", "out/inv/A.v"]);
        RocqClaim::lemma("A_Tick", "out/attempt1/A_Tick.v", files).unwrap()
    }

    /// The lemma whose second attempt proves it, from the whole invariant.
    pub fn lemma_b() -> RocqClaim {
        let files = names(&["out/Spec.v", "out/Tactic.v", "out/inv/A.v", "out/inv/B.v"]);
        RocqClaim::lemma("B_Tick", "out/attempt2/B_Tick.v", files).unwrap()
    }

    /// The theorem.
    pub fn theorem() -> RocqClaim {
        let files = names(&[
            "out/Spec.v",
            "out/Tactic.v",
            "out/inv/A.v",
            "out/inv/B.v",
            "out/attempt1/A_Tick.v",
            "out/attempt2/B_Tick.v",
        ]);
        RocqClaim::theorem("safety", "out/Safety.v", files).unwrap()
    }

    /// Every claim of the translated specification, in the record's order.
    pub fn claims() -> Vec<RocqClaim> {
        vec![
            Self::comparison(),
            Self::lemma_a(),
            Self::lemma_b(),
            Self::theorem(),
        ]
    }

    /// Every claim of the specification written in Rocq, in the record's order.
    pub fn counter_claims() -> Vec<RocqClaim> {
        vec![
            RocqClaim::lemma("Step_ok", "hand/Step_ok.v", names(&["Spec.v"])).unwrap(),
            RocqClaim::theorem("safety", "Safety.v", names(&["Spec.v", "hand/Step_ok.v"])).unwrap(),
        ]
    }

    /// The proof of the translated specification.
    pub fn proof(&self) -> RocqProof {
        let root = self.checkout.root();
        RocqProof::new(root.join("examples/toy"), root, None)
    }

    /// The proof of the specification written in Rocq.
    pub fn counter(&self) -> RocqProof {
        let root = self.checkout.root();
        RocqProof::new(root.join("examples/counter"), root, None)
    }

    /// The record of the translated specification, opened.
    pub fn open(&self) -> RocqRecord {
        RocqRecord::open(self.proof()).unwrap()
    }

    /// The status of the translated specification's record, and its problems.
    pub fn compare(&self) -> (Status, Vec<String>) {
        compare(&self.proof())
    }

    /// The names of the claims that are still known, the comparison's `comparison`.
    pub fn known(&self) -> Vec<String> {
        self.open().known().iter().map(name_of).collect()
    }

    /// What the binary prints for the command line `text` on the checkout, and its exit status.
    pub fn run(&self, text: &str) -> (String, u8) {
        let args: Vec<String> = text.split(' ').map(str::to_owned).collect();
        let command = Command::parse(&args, self.checkout.root()).unwrap();
        let (mut out, mut errors) = (Vec::new(), Vec::new());
        let status = command
            .run(&mut std::io::empty(), &mut out, &mut errors)
            .unwrap();
        (String::from_utf8(out).unwrap(), status)
    }
}

/// The status of the record of `proof`, and its problems.
pub fn compare(proof: &RocqProof) -> (Status, Vec<String>) {
    let comparison = proof.compare().unwrap();
    (comparison.status(), comparison.problems().to_vec())
}

/// The name of a claim: `comparison`, or that of its lemma or theorem.
pub fn name_of(claim: &RocqClaim) -> String {
    use ultrastate_receipts::RocqSubject::{Comparison, Lemma, Theorem};
    match claim.subject() {
        Comparison(_) => "comparison".to_owned(),
        Lemma { name, .. } | Theorem { name, .. } => name.clone(),
    }
}
