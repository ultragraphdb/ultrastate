-- Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
--
-- Licensed under the Apache License, Version 2.0 (the "License").
-- SPDX-License-Identifier: Apache-2.0
import UltrastateGraph.Core.Notation

/-!
A program of domains wider than 16 bits, whose constructors the printers'
checks offer the edges and values drawn from the seed: unsigned and signed,
one with a predicate; a record with a relation between two of them; and the
operations on them whose printed form depends on their width.
-/

namespace UltrastateGraphTest.Utils.Wide

open UltrastateGraph.Core

def prog : Prog := core! {
  domain Ticket := 0 ..= 100000 where x % 7 != 3
  domain Offset := -3000000000 ..= 3000000000
  domain Count := 1 ..= 4000000000
  record S { t : Ticket, lo : Offset, hi : Offset, c : Count } where lo <= hi
  enum Ev { Tick, Take { t : Ticket } }
  enum Out { Taken { t : Ticket } }
  state S
  event Ev
  output Out
  outbox 1
  reads gap() -> i64 { state.hi - state.lo }
  reads share(k : Count) -> u32 { state.c / k % k }
  reads total() -> u64 { u64::from(state.c) + u64::from(state.t) }
  reads ticketOf(x : u32) -> Option Ticket { Ticket::new(x) }
  reads below(x : i64) -> bool { x < state.lo || x >= state.hi }
  action shrink() { state.hi := state.lo }
  action take() {
    match event {
      Take(t) => { state.t := t; emit Out::Taken(t) }
      _ => { emit Out::Taken(state.t) }
    }
  }
}

end UltrastateGraphTest.Utils.Wide
