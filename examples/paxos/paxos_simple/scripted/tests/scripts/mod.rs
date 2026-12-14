// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The scripted runs of *The Part-Time Parliament*'s Synod protocol (§2.3, appendix A1) on the
//! generated cluster: each applies its events from the initial state and asserts the states and
//! messages the paper prescribes, while [`paxos_single_scripted::ScriptedRun`] checks each step
//! against the specification.

#[cfg(test)]
mod one_ballot_tests;
#[cfg(test)]
mod second_ballot_tests;
