// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

#[cfg(test)]
pub mod arm_walk_calls_tests;
#[cfg(test)]
pub mod arm_walk_places_tests;
#[cfg(test)]
pub mod arm_walk_values_tests;

use ultrastate_reads::CoreSource;

/// The operators the arms under test call, in the words of the generator.
const CORE: &str = "
    pub struct Node { me: u8, log: Seq, bal: u8, votes: [Slot; 3], status: u8 }
    fn quiet(s: Node) -> Out { Out { node: s, out: None } }
    fn at<T: Copy, const L: usize>(a: &[T; L], i: i32) -> T { const { assert!(L > 0) }; a[i] }
    fn at_mut<T, const L: usize>(a: &mut [T; L], i: i32) -> Option<&mut T> {
        let found = usize::try_from(i).ok().filter(|&k| k < L);
        debug_assert!(found.is_some(), \"a key in the function's domain (T3)\");
        found.and_then(|k| a.get_mut(k))
    }
    impl Seq { fn item(self, i: i32) -> i32 { i } fn digest(&self) -> i32 { 0 } }
";

/// The fields an arm of value `body` reads, separated by spaces, in a core that also holds
/// `items`; after a `!`, why the whole node counts as read.
fn reads_with(items: &str, body: &str) -> String {
    reads_in(CORE, items, body)
}

/// [`reads_with`], the operators those of `core`.
fn reads_in(core: &str, items: &str, body: &str) -> String {
    let step = format!("fn step(s: Node, e: E) -> Out {{ match e {{ E::A {{ x }} => {body} }} }}");
    let files = [("core.rs", core), ("items.rs", items), ("step.rs", &step)];
    let arms = CoreSource::parse(&files).unwrap().arm_reads().unwrap();
    let fields: Vec<&str> = arms[0].fields().iter().map(String::as_str).collect();
    let whole = arms[0].whole().map(|why| format!("! {why}"));
    fields
        .into_iter()
        .chain(whole.as_deref())
        .collect::<Vec<_>>()
        .join(" ")
}

/// [`reads_with`] no other items.
fn reads(body: &str) -> String {
    reads_with("", body)
}
