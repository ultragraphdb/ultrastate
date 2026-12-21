// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::path::Path;

use ultrastate_receipts::ReceiptError;

#[test]
fn each_error_says_what_failed() {
    let missing = std::io::Error::from(std::io::ErrorKind::NotFound);
    let io = ReceiptError::io(Path::new("a/b.md"), &missing);
    assert_eq!(io.to_string(), format!("a/b.md: {missing}"));
    assert!(matches!(io, ReceiptError::Io { ref path, .. } if path == "a/b.md"));
    let invalid = ReceiptError::invalid("no module M in f");
    assert_eq!(
        invalid,
        ReceiptError::Invalid("no module M in f".to_owned())
    );
    assert_eq!(invalid.to_string(), "no module M in f");
}
