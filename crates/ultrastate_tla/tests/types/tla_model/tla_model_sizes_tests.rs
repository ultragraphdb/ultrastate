// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::collections::BTreeMap;
use std::path::PathBuf;

use ultrastate_tla::{ModelSizes, TlaModel, TlaType};

use crate::utils_tests::process::in_own_process;

/// The file `name` of the fixtures of sizes.
fn fixture(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/sizes")
        .join(name)
}

/// The fixture's model at the sizes of `Production.cfg`.
fn production() -> TlaModel {
    let model = TlaModel::load(&fixture("Sized.cfg")).unwrap();
    let sizes = ModelSizes::read(&fixture("Production.cfg")).unwrap();
    model.with_sizes(&sizes).unwrap()
}

/// The bounds of the set of integers `ty`.
fn bounds(ty: &TlaType) -> (i64, i64) {
    let TlaType::Int(domain) = ty else {
        panic!("{ty:?}");
    };
    domain.values().span().unwrap()
}

/// 65,536 slots of times up to 2^63 - 1 are typed from the bounds of their intervals.
#[test]
fn an_interval_takes_the_sizes() {
    let peak = in_own_process(module_path!(), "an_interval_takes_the_sizes", || {
        let model = production();
        assert!(model.is_resized());
        let constants: Vec<String> = model.constants().iter().map(ToString::to_string).collect();
        assert_eq!(
            constants,
            [
                "N = 65536",
                "Max = 9223372036854775807",
                "Buggy = FALSE",
                "Replaced = <- Last",
            ]
        );
        assert_eq!(bounds(&model.type_of("Slot").unwrap()), (0, 65_535));
        assert_eq!(bounds(&model.type_of("Time").unwrap()), (0, i64::MAX));
        let shifted = bounds(&model.type_of("Shifted").unwrap());
        assert_eq!(shifted, (-65_536, i64::MAX - 1));
        let TlaType::Function(table) = model.type_of("Table").unwrap() else {
            panic!("a function set");
        };
        assert_eq!(bounds(table.range()), (0, i64::MAX));
        assert_eq!(table.range().cardinality(), Some(1 << 63));
        assert!(matches!(model.type_of("Row"), Ok(TlaType::Record(_))));

        let kept = model.type_of("Kept").unwrap();
        assert_eq!(
            kept.cardinality(),
            Some(2),
            "a set without a resized constant"
        );
        let own = model.module().definition("Kept").unwrap();
        assert_eq!(model.eval_definition(own).unwrap().to_string(), "{1, 3}");
    });
    assert!(peak < 200, "{peak} MB");
}

/// What `tla-rs` would compute at the model's sizes is refused at any others, and at the model's own
/// when they are given as sizes.
#[test]
fn every_other_use_of_a_resized_constant_is_refused() {
    let name = "every_other_use_of_a_resized_constant_is_refused";
    let peak = in_own_process(module_path!(), name, || {
        let resized = production();
        let model = TlaModel::load(&fixture("Sized.cfg")).unwrap();
        let own = model.with_sizes(&model.own_sizes()).unwrap();
        for (set, constant, place) in [
            ("Even", "Max", "Sized.tla:9"),
            ("Chosen", "Max", "Sized.tla:16"),
            ("Through", "N", "Sized.tla:17"),
            ("Counted", "N", "Sized.tla:8"),
            ("OptTime", "Max", "Sized.tla:9"),
            ("Queue", "N", "Sized.tla:21"),
            ("Nested", "N", "Sized.tla:22"),
            ("Applied", "N", "Sized.tla:23"),
            ("Passed", "N", "Sized.tla:24"),
            ("Looked", "Max", "Sized.tla:25"),
            ("Swapped", "N", "Sized.tla:17"),
            ("InInstance", "N", "SizedInner.tla:5"),
            ("InParameterized", "N", "Sized.tla:32"),
        ] {
            assert!(model.type_of(set).is_ok(), "{set} at the model's sizes");
            for sized in [&resized, &own] {
                let error = sized.type_of(set).unwrap_err().to_string();
                let read = format!("it reads the constant {constant} at {place}:");
                assert!(error.contains(&read), "{set}: {error}");
                assert!(error.contains("--sizes resizes"), "{set}: {error}");
            }
            let def = resized.module().definition(set).unwrap();
            if set != "Queue" {
                assert!(resized.eval_definition(def).is_err(), "{set}");
            }
        }
        assert_eq!(bounds(&own.type_of("Past").unwrap()), (0, 5));
        // Max + 1 leaves i64: no interval, and nothing for tla-rs either.
        assert!(resized.type_of("Past").is_err());
    });
    assert!(peak < 200, "{peak} MB");
}

#[test]
fn the_sizes_give_every_integer_constant_and_no_other() {
    let name = "the_sizes_give_every_integer_constant_and_no_other";
    let _peak = in_own_process(module_path!(), name, || {
        let model = TlaModel::load(&fixture("Sized.cfg")).unwrap();
        assert!(!model.is_resized());
        let own = model.own_sizes();
        let values: Vec<(&str, i64)> = own.values().iter().map(|(n, v)| (n.as_str(), *v)).collect();
        assert_eq!(values, [("Max", 4), ("N", 3)]);
        let refused = |sizes: BTreeMap<String, i64>| {
            let error = model.with_sizes(&ModelSizes::new("P.cfg", sizes));
            error.err().unwrap().to_string()
        };
        let mut fewer = own.values().clone();
        let _max = fewer.remove("Max");
        assert_eq!(
            refused(fewer),
            "the sizes of P.cfg: no size of the constant Max, an integer of the model"
        );
        for other in ["Buggy", "Replaced", "Slot", "Absent"] {
            let mut more = own.values().clone();
            let _new = more.insert(other.to_owned(), 1);
            let error = refused(more);
            let expected = format!("the model has no integer constant {other}, so it has no size");
            assert!(error.contains(&expected), "{error}");
        }
    });
}
