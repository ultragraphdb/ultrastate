// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use ultrastate_receipts::UsageError;

#[test]
fn a_usage_error_is_its_sentence() {
    let error = UsageError::new("--root needs a value");
    assert_eq!(error.to_string(), "--root needs a value");
    assert_eq!(error, UsageError::new("--root needs a value".to_owned()));
}
