// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from longshore's explorer (`longshore_explore`, its snapshot
// explorer's world), Apache-2.0.

//! A world kept in this thread's arena, copied and put back whole.

use super::arena::{installed, off, on, reset, used, wrap_panic_hook};
use crate::types::ArenaCopy;
use crate::utils::world_fns::panic_message;
use crate::KeptInArena;
use std::any::Any;
use std::marker::PhantomData;
use std::panic::{catch_unwind, resume_unwind, AssertUnwindSafe};
use std::ptr::{self, NonNull};
use std::sync::atomic::{AtomicU64, Ordering};

/// The builds of worlds so far, which tell their copies apart.
static BUILDS: AtomicU64 = AtomicU64::new(0);

thread_local! {
    /// Whether this thread's arena holds a world.
    static BUSY: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// The world of a scenario kept in this thread's arena: built first thing
/// in the emptied arena, stepped with the arena on, copied by saving the
/// arena's bytes in use and put back by copying them back. It never leaves
/// its thread, and is never dropped: its memory is the arena's.
pub(crate) struct ArenaWorld<S: KeptInArena> {
    world: NonNull<S::World>,
    base: NonNull<u8>,
    build: u64,
    _thread: PhantomData<*mut S::World>,
}

impl<S: KeptInArena> ArenaWorld<S> {
    /// Empty this thread's arena and build the world `make` returns in it;
    /// why not, when the binary's global allocator is not the arena or the
    /// thread's arena holds another world.
    ///
    /// # Panics
    ///
    /// When `make` panics: with its message, made outside the arena.
    pub(crate) fn build(make: impl FnOnce() -> S::World) -> Result<Self, &'static str> {
        if !installed() {
            return Err("the global allocator is not ultrastate_sweep::Arena");
        }
        if BUSY.with(|b| b.replace(true)) {
            return Err("this thread's arena holds another world");
        }
        wrap_panic_hook();
        // The thread's handle, which std makes when first asked for: made
        // outside the arena.
        drop(std::thread::current());
        let Some(base) = reset().and_then(NonNull::new) else {
            BUSY.with(|b| b.set(false));
            return Err("no region of memory could be had for this thread's arena");
        };
        let built = catch_unwind(AssertUnwindSafe(|| {
            on(|| {
                let slot = Box::<S::World>::new_uninit();
                NonNull::from(Box::leak(Box::write(slot, make())))
            })
        }));
        match built {
            Ok(world) => Ok(Self {
                world,
                base,
                build: BUILDS.fetch_add(1, Ordering::Relaxed),
                _thread: PhantomData,
            }),
            Err(payload) => {
                BUSY.with(|b| b.set(false));
                resume_unwind(outside(payload.as_ref()))
            }
        }
    }

    /// The world.
    pub(crate) fn get(&self) -> &S::World {
        // SAFETY: `world` points at the world built in this thread's arena,
        // and every `restore` puts back bytes saved from it, so a valid
        // world stands there; `&self` keeps it from being changed.
        unsafe { self.world.as_ref() }
    }

    /// Run `f` on the world with this thread's allocations in its arena.
    /// What `f` returns holds nothing it allocated.
    ///
    /// # Panics
    ///
    /// When `f` panics: with its message, made outside the arena.
    pub(crate) fn with<R>(&mut self, f: impl FnOnce(&mut S::World) -> R) -> R {
        // SAFETY: as for `get`; `&mut self` makes this the one reference.
        let world = unsafe { self.world.as_mut() };
        match catch_unwind(AssertUnwindSafe(|| on(|| f(world)))) {
            Ok(r) => r,
            Err(payload) => resume_unwind(outside(payload.as_ref())),
        }
    }

    /// A copy of the world: the arena's bytes in use, saved in the room of
    /// `reuse` where one is given.
    pub(crate) fn save(&self, reuse: Option<ArenaCopy>) -> ArenaCopy {
        // SAFETY: `base` is this thread's region, from `reset`.
        let len = unsafe { used(self.base.as_ptr()) };
        let mut bytes = reuse.map(|c| c.bytes).unwrap_or_default();
        bytes.clear();
        bytes.reserve(len);
        // SAFETY: the region's first `len` bytes are mapped, and only this
        // thread, which is here, writes them. The copy is untyped, so bytes
        // never written are copied as they are, into room for `len` bytes
        // that need no initialising.
        unsafe {
            ptr::copy_nonoverlapping(
                self.base.as_ptr().cast_const(),
                bytes.as_mut_ptr().cast::<u8>(),
                len,
            );
            bytes.set_len(len);
        }
        ArenaCopy {
            bytes,
            build: self.build,
        }
    }

    /// Put `copy` back in place of the world.
    ///
    /// # Panics
    ///
    /// When `copy` was saved from another world.
    pub(crate) fn restore(&mut self, copy: &ArenaCopy) {
        assert_eq!(copy.build, self.build, "a copy of another world");
        // SAFETY: `copy` was saved from this world (its build says so, one
        // build to a world) on this thread (a world never leaves its
        // thread), after the build and outside `with`, so its bytes hold a
        // valid world at `world` and all it points to, and its first word
        // says where the next allocation starts. `&mut self` holds the only
        // reference to the world.
        unsafe {
            ptr::copy_nonoverlapping(
                copy.bytes.as_ptr().cast::<u8>(),
                self.base.as_ptr(),
                copy.bytes.len(),
            );
        }
    }
}

/// The message of a panic's `payload`, made outside the arena to be raised
/// in its place: the payload may lie in the arena, which the next world on
/// the thread overwrites.
fn outside(payload: &(dyn Any + Send)) -> Box<dyn Any + Send> {
    off(|| Box::new(panic_message(payload)))
}

impl<S: KeptInArena> Drop for ArenaWorld<S> {
    /// Free the thread's arena for the next world; the world itself is
    /// not dropped.
    fn drop(&mut self) {
        BUSY.with(|b| b.set(false));
    }
}
