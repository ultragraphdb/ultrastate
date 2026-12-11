// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from longshore's explorer (`longshore_explore`, its arena),
// Apache-2.0.

//! The allocator an exploration keeps its world in.
//!
//! A world allocates what it needs as it is built and stepped, so all of
//! it can live in one region of memory, and a copy of the region's bytes
//! in use is the whole world, to put back later in the same place, where
//! every pointer in it still points. A binary that explores installs
//! [`Arena`] as its global allocator. While a thread has its arena turned
//! on, also while it panics, what that thread allocates comes from its own
//! region, one allocation after another, and is never freed there: putting
//! a copy back puts back where the next allocation starts, which the
//! region's first word holds. Everything else goes to the allocator the
//! arena wraps, and so does what the panic hook allocates: the first world
//! built wraps the hook to run with the arena off.
//!
//! A region is the address space of [`RESERVE`] bytes, mapped when a
//! thread first needs it, its pages used as touched; when the thread ends,
//! the next thread to need a region takes it over. A region is never
//! unmapped, so memory from one is always told apart from the wrapped
//! allocator's.

mod arena_global_alloc;
mod arena_hook;
mod arena_region;

pub(crate) use arena_hook::wrap_panic_hook;
pub(crate) use arena_region::{installed, off, on, reset, used};

/// The address space a thread's region takes; pages are used as touched.
#[cfg(not(miri))]
pub(crate) const RESERVE: usize = 1 << 32;
/// The address space a thread's region takes under Miri, which backs a
/// mapping whole: 16 MiB.
#[cfg(miri)]
pub(crate) const RESERVE: usize = 1 << 24;

/// The global allocator of a binary that explores worlds in the arena,
/// around the allocator `A` that serves everything outside a thread's
/// arena:
///
/// ```rust,ignore
/// #[global_allocator]
/// static ALLOC: ultrastate_sweep::Arena<std::alloc::System> =
///     ultrastate_sweep::Arena::new(std::alloc::System);
/// ```
#[derive(Debug)]
pub struct Arena<A> {
    inner: A,
}

impl<A> Arena<A> {
    /// The arena around `inner`; `const`, for a `#[global_allocator]`
    /// static.
    pub const fn new(inner: A) -> Self {
        Self { inner }
    }
}
