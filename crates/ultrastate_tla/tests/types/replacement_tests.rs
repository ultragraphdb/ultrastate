// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::path::Path;

use ultrastate_tla::TlaModel;

use crate::utils_tests::process::in_own_process;
use crate::utils_tests::synod_model;

/// The module the node instances: `Step` reads `Limit` through `Cut`, a property alone `Big`.
const INNER: &str = "---- MODULE Inner ----
EXTENDS Integers
Limit == 1
Cut(x) == IF x > Limit THEN Limit ELSE x
Big == 9
Claim(x) == x < Big
====
";

const SPEC: &str = "---- MODULE Case ----
EXTENDS Integers
I == INSTANCE Inner
Node == [n : 0..1]
Event == [tag : {\"M\"}, v : 0..1]
InitNode(p) == [n |-> 0]
Step(s, e) == CASE e.tag = \"M\" -> [s EXCEPT !.n = I!Cut(e.v)]
Small == I!Claim(3)
MCLimit == 0
MCBig == 4
====
";

#[test]
fn a_replacement_in_an_instanced_module_is_in_the_core_where_the_step_reads_it() {
    let name = "a_replacement_in_an_instanced_module_is_in_the_core_where_the_step_reads_it";
    let _peak_mb = in_own_process(module_path!(), name, || {
        let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join("replacement");
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(folder.join("Inner.tla"), INNER).unwrap();
        std::fs::write(folder.join("Case.tla"), SPEC).unwrap();
        let config = "CONSTANT Limit <-[Inner] MCLimit Big <-[Inner] MCBig\nPROPERTY Small\n";
        std::fs::write(folder.join("Case.cfg"), config).unwrap();
        let model = TlaModel::load(&folder.join("Case.cfg")).unwrap();
        // An invariant the core translates reads what `Small` does.
        for (translated, big) in [(vec![], false), (vec!["Small".to_owned()], true)] {
            let found = model.replacements(&translated);
            let found: Vec<(&str, &str, bool)> = (found.iter())
                .map(|replaced| (replaced.name(), replaced.line(), replaced.in_core()))
                .collect();
            let expected = [
                ("Limit", "Limit <-[Inner] MCLimit", true),
                ("Big", "Big <-[Inner] MCBig", big),
            ];
            assert_eq!(found, expected, "{translated:?}");
        }
    });
}

#[test]
fn synod_replaces_the_ballots_of_voting_which_its_core_does_not_read() {
    let translated = ["TypeOK".to_owned(), "Consistent".to_owned()];
    let found = synod_model().replacements(&translated);
    let [ballot] = found.as_slice() else {
        panic!("{found:?}")
    };
    assert_eq!(ballot.line(), "Ballot <-[Voting] MCBallot");
    assert!(!ballot.in_core());
}
