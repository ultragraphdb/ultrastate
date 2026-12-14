// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! `gen` on the Synod specification loaded through each of its root modules.

use crate::utils_tests::{bodies, committed_crate, run_gen, scratch, stderr, synod_spec};

/// The priest's code is the same whichever root module is loaded; the cluster's root adds the
/// cluster, its modules and its entries in `lib.rs`.
#[test]
fn the_same_priest_whichever_root_module_is_loaded() {
    let copy = scratch("gen_root_modules").join("spec");
    copy_dir(&synod_spec(), &copy);
    std::fs::write(
        copy.join("SynodPriest.cfg"),
        "CONSTANTS\n  N = 3\n  MaxBallot = 1\n  MaxDecree = 1\n  Buggy = FALSE\n",
    )
    .unwrap();
    let mut crates = Vec::new();
    for config in ["MCSynodCluster.cfg", "SynodPriest.cfg"] {
        let out = scratch(&format!("gen_root_{config}"));
        let cfg = copy.join(config);
        let output = run_gen(&[
            "--multiple_out_files",
            "--folder_out_name=paxos_single",
            copy.to_str().unwrap(),
            cfg.to_str().unwrap(),
            out.to_str().unwrap(),
        ]);
        assert!(output.status.success(), "{config}: {}", stderr(&output));
        crates.push(bodies(&out.join("paxos_single")));
    }
    let (cluster, priest) = (&crates[0], &crates[1]);
    assert_eq!(*cluster, bodies(&committed_crate()));
    let lib = std::path::Path::new("src/lib.rs");
    let without_cluster = |files: &[(std::path::PathBuf, String)]| {
        files
            .iter()
            .filter(|(path, _)| path != lib && !path.starts_with("src/cluster"))
            .cloned()
            .collect::<Vec<_>>()
    };
    assert_eq!(without_cluster(cluster), without_cluster(priest));
    assert!(
        !priest
            .iter()
            .any(|(path, _)| path.starts_with("src/cluster"))
    );
    assert!(
        cluster
            .iter()
            .any(|(path, _)| path.ends_with("cluster/mod.rs"))
    );
    let lib_of = |files: &[(std::path::PathBuf, String)]| {
        files
            .iter()
            .find(|(path, _)| path == lib)
            .map(|(_, text)| text.clone())
            .unwrap()
    };
    let (cluster_lib, priest_lib) = (lib_of(cluster), lib_of(priest));
    assert!(cluster_lib.contains("mod cluster;"), "{cluster_lib}");
    assert!(!priest_lib.contains("cluster"), "{priest_lib}");
}

/// Copies the folder `from`, with its subfolders, to `to`.
fn copy_dir(from: &std::path::Path, to: &std::path::Path) {
    std::fs::create_dir_all(to).unwrap();
    for entry in std::fs::read_dir(from).unwrap() {
        let path = entry.unwrap().path();
        let target = to.join(path.file_name().unwrap());
        if path.is_dir() {
            copy_dir(&path, &target);
        } else {
            let _bytes = std::fs::copy(&path, &target).unwrap();
        }
    }
}
