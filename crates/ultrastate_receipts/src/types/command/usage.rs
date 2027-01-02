// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Usage string printed by `ultrastate_receipts`.

/// How the binary is called.
pub const USAGE: &str = "\
usage: ultrastate_receipts <command> [--root DIR] ...
  check                       compare every receipt and proof record; exit 1 on a failure
  stale [--targets WHICH]     the make targets to run, as one line of JSON (stale, all, proofs,
                              rocq, cores, clusters)
  stale --rows                the scheduled rows without a current entry, one a line
  adopt FOLDER                take over the better receipts and records kept in FOLDER
  status FILE                 the status of one receipt or record, and its problems
  write proof EXAMPLE [--module NAME]... [--print]
                              seal the proof record of EXAMPLE from the text on standard input
  write named FILE SOURCE...  seal FILE (- for standard output) from the text on standard input;
                              a SOURCE is --file KIND:NAME=PATH, --core NAME=PATH,
                              --value KIND:NAME=VALUE, --text KIND:NAME=TEXT or --pin NAME
  seal FILE                   seal the text on standard input into FILE (- for standard output)
  names model EXAMPLE CONFIG [--core NAME=PATH] [--covering]
                              the named lines of a receipt, exploration, or covering record of the
                              model CONFIG of EXAMPLE
  names scheduled             the named lines of the receipt of the scheduled models, by row
  names rocq EXAMPLE          the named lines of what the cases of EXAMPLE's Rocq translation are
                              computed from: the file sources.txt of their folder
  gate [FOLDER]... [--only NAME...] [--build DIR] [--cases DIR] [--rocq PROGRAM]
       [--jobs N] [--memory-mb N] [--seconds N]
                              prove the Rocq lemmas of each FOLDER that holds a rocq/, or of every
                              one below the root, and record them; NAME is a lemma, theorem,
                              executable or comparison; exit 0 proved, 1 not proved, 2 could not run
  gate --self-test            run the gate on conformance/fixtures/rocq; exit 1 unless it refuses
                              each error of conformance/refused/rocq.txt
  gate --core FOLDER --files DIR [--build DIR] [--rocq PROGRAM] [--rustc PROGRAM]
       [--jobs N] [--memory-mb N] [--seconds N]
                              verify the generated Rust core of FOLDER against Spec.v using lemma
                              files from DIR and seal rocq/core.receipt.md
  gate --core --self-test     run the core gate on conformance/fixtures/core; exit 1 unless it
                              refuses each error of conformance/refused/rust.txt
  gate --covering FOLDER --files DIR [--build DIR] [--rocq PROGRAM]
       [--jobs N] [--memory-mb N] [--seconds N]
                              verify UltraCluster covering lemmas for FOLDER without writing a receipt
  gate --covering --self-test run the covering gate self-test
  gate --states FOLDER --files DIR [--explorer PROGRAM | --cargo PROGRAM]
       [--build DIR] [--rocq PROGRAM] [--jobs N] [--memory-mb N] [--seconds N]
                              verify kept exploration states for FOLDER without writing a receipt
  gate --states --self-test   run the states gate self-test
  gate --cluster FOLDER --files DIR [--cargo PROGRAM] [--build DIR] [--rocq PROGRAM]
       [--jobs N] [--memory-mb N] [--seconds N]
                              verify covering + states for FOLDER and seal rocq/cluster.receipt.md
  gate --cluster --self-test  run the cluster gate self-test
  pins [NAME]...              the commits the root pins, of tla-rs and tlapm unless named
check, stale, status and gate take --library DIR, the folder of the shared Rocq library, instead of the
root's rocq/lib";
