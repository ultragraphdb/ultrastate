// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::path::{Path, PathBuf};

use ultrastate_receipts::RocqProof;

#[test]
fn the_places_of_a_proof() {
    let root = Path::new("/r");
    let proof = RocqProof::new("/r/examples/e", root, None);
    assert_eq!(proof.example(), Path::new("/r/examples/e"));
    assert_eq!(proof.root(), root);
    assert_eq!(proof.folder(), PathBuf::from("/r/examples/e/rocq"));
    assert_eq!(
        proof.file(),
        PathBuf::from("/r/examples/e/rocq/rocq.receipt.md")
    );
    assert_eq!(proof.library(), PathBuf::from("/r/rocq/lib"));
    let given = RocqProof::new("/r/e", root, Some(Path::new("/other/lib")));
    assert_eq!(given.library(), PathBuf::from("/other/lib"));
}

#[test]
fn a_record_is_known_by_its_name_and_its_folder() {
    let root = Path::new("/r");
    let of = |file: &str| RocqProof::of_record(Path::new(file), root, None);
    assert_eq!(
        of("/r/examples/e/rocq/rocq.receipt.md"),
        Some(RocqProof::new("/r/examples/e", root, None))
    );
    assert_eq!(
        of("/r/rocq/rocq.receipt.md"),
        Some(RocqProof::new("/r", root, None))
    );
    for file in [
        "/r/examples/e/proof/rocq.receipt.md",
        "/r/examples/e/rocq/proof.receipt.md",
        "/r/examples/e/rocq/out/rocq.receipt.md",
        "/",
    ] {
        assert_eq!(of(file), None, "{file}");
    }
}
