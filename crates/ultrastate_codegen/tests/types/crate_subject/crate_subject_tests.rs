// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use ultrastate_codegen::CrateSubject;

#[test]
fn names_the_synod_priest() {
    let subject = CrateSubject::of("SynodPriest");
    assert_eq!(
        subject.title(),
        "The Synod priest of *The Part-Time Parliament*"
    );
    assert_eq!(
        subject.plain_title(),
        "The Synod priest of The Part-Time Parliament"
    );
    assert_eq!(subject.short(), "The Synod priest");
    assert_eq!(subject.noun(), "priest");
}

#[test]
fn names_any_other_module_the_node() {
    let subject = CrateSubject::of("Counter");
    assert_eq!(subject.title(), "The node");
    assert_eq!(subject.plain_title(), "The node");
    assert_eq!(subject.short(), "The node");
    assert_eq!(subject.noun(), "node");
}
