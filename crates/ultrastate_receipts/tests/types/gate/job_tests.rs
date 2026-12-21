// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::path::Path;

use ultrastate_receipts::Job;

#[test]
fn a_job_holds_its_command_and_its_folder() {
    let job = Job::new("rocq", "/b").arg("compile").args(["-Q", "a b"]);
    assert_eq!(job.command(), ["rocq", "compile", "-Q", "a b"]);
    assert_eq!(job.folder(), Path::new("/b"));
}
