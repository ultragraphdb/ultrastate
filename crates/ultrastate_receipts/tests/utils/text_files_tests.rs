// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use ultrastate_receipts::{read_record, read_text, universal_newlines, write_whole, ReceiptError};

use crate::utils_tests::Scratch;

#[test]
fn text_is_read_with_its_line_breaks_made_one() {
    assert_eq!(universal_newlines("a\r\nb\rc\n"), "a\nb\nc\n");
    let scratch = Scratch::new();
    let file = scratch.put("t", "a\r\nb\r");
    assert_eq!(read_text(&file).unwrap(), "a\nb\n");
    std::fs::write(&file, [b'a', 0xff]).unwrap();
    assert_eq!(
        read_text(&file).unwrap_err(),
        ReceiptError::invalid(format!("{}: not UTF-8", file.display()))
    );
    assert!(matches!(
        read_text(&scratch.root().join("none")),
        Err(ReceiptError::Io { .. })
    ));
}

#[test]
fn a_record_is_read_as_its_bytes_are() {
    let scratch = Scratch::new();
    let file = scratch.put("r", "a\r\n");
    assert_eq!(read_record(&file).unwrap().as_deref(), Some("a\r\n"));
    std::fs::write(&file, [b'a', 0xff]).unwrap();
    assert_eq!(read_record(&file).unwrap().as_deref(), Some("a\u{fffd}"));
    assert_eq!(read_record(&scratch.root().join("none")).unwrap(), None);
}

#[test]
fn a_file_is_written_whole() {
    let scratch = Scratch::new();
    let file = scratch.put("a.receipt.md", "old");
    write_whole(&file, b"new\n").unwrap();
    assert_eq!(scratch.read("a.receipt.md"), "new\n");
    let names: Vec<_> = std::fs::read_dir(scratch.root())
        .unwrap()
        .map(|e| e.unwrap().file_name())
        .collect();
    assert_eq!(names, ["a.receipt.md"]);
    let missing = scratch.root().join("none/b.md");
    assert!(matches!(
        write_whole(&missing, b"x"),
        Err(ReceiptError::Io { .. })
    ));
    let folder = scratch.root().join("folder");
    std::fs::create_dir_all(folder.join("inner")).unwrap();
    assert!(matches!(
        write_whole(&folder, b"x"),
        Err(ReceiptError::Io { .. })
    ));
}
