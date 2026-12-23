// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use ultrastate_receipts::RocqClaim;

use crate::utils_tests::ToyRocq;

#[test]
fn a_claim_is_read_as_it_was_written() {
    let mut claims = ToyRocq::claims();
    claims.extend(ToyRocq::counter_claims());
    claims.push(RocqClaim::theorem("t", "S.v", []).unwrap());
    let text: String = claims
        .iter()
        .map(|claim| format!("{claim}\nprose, - Lemma `x`\n"))
        .collect();
    assert_eq!(RocqClaim::read_all(&text).unwrap(), claims);
    for claim in claims {
        assert_eq!(RocqClaim::parse(&claim.to_string()), Some(claim));
    }
}

#[test]
fn a_line_written_otherwise_is_no_claim() {
    for line in [
        "- Lemma `L`",
        "- Lemma L by `f`",
        "- Lemma `L` by `f` ",
        "- Lemma `L` by `f`: ",
        "- Lemma `L` by `f`: Proof",
        "- Lemma `L` by `f`: Proof `b`, `a`",
        "- Lemma `L` by `f`: Proof `a`, `a`",
        "- Lemma `L` by `f`: Proof `a`; Proof `b`",
        "- Lemma `L` by `f`: Proof `f`",
        "- Lemma `L` by `f`: Module `M.tla`",
        "- Lemma `L` by `f`: File `a`",
        "- Lemma `L` by `../f`",
        "- Theorem `t`",
        "- Theorem `t` by `S.v`: `a`",
        "- Comparison of nothing",
        "- Comparison of `Step`",
        "- Comparison of 1 `Step`",
        "- Comparison of 01 `Step`: Proof `out/Exec.v`, `out/Spec.v`, `proof.txt`",
        "- Comparison with 1 `Step`: Proof `out/Exec.v`, `out/Spec.v`, `proof.txt`",
    ] {
        assert_eq!(RocqClaim::parse(line), None, "{line}");
        assert_eq!(
            RocqClaim::read_all(&format!("a\n{line}\n"))
                .unwrap_err()
                .to_string(),
            format!("no claim is written `{line}`")
        );
    }
    assert_eq!(RocqClaim::parse("- Version `rocq`: `9`"), None);
    assert_eq!(RocqClaim::read_all("- Version `rocq`: `9`\n").unwrap(), []);
}
