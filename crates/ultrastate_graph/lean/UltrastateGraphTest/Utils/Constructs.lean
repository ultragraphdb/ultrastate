-- Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
--
-- Licensed under the Apache License, Version 2.0 (the "License").
-- SPDX-License-Identifier: Apache-2.0
import UltrastateGraph.Core.Notation

/-!
A program the printer's tests share, of the constructs the other fixtures
leave out: domains with predicates, signed and wide; a record with a
relation; types larger than 256 bytes, passed by reference; nested `if`s;
the operations whose printed form depends on their operands' types.
-/

namespace UltrastateGraphTest.Utils.Constructs

open UltrastateGraph.Core

def prog : Prog := core! {
  domain Small := 0 ..= 9
  domain Odd := 1 ..= 7 where x % 2 == 1
  domain Few := -4 ..= 4 where !(x == 0) && x % 3 != 0
  domain Wide := 0 ..= 300
  domain Idx := 0 ..= 39
  record P { a : Small, b : Small } where a <= b
  record Big { xs : [u64; 40] }
  record S { n : Small, p : P, big : Big, log : Seq Small 4, arr : [Small; 3], f : Few, long : Seq u64 40 }
  enum Ev { Tick, Put { v : Small, w : Small }, Load { b : Big } }
  enum Out { Done { n : Small } }
  state S
  event Ev
  output Out
  outbox 2
  reads order(x : P, y : P) -> bool { x < y && !(x == y) }
  reads sum(b : Big) -> u64 { b.xs[0u8] + b.xs[39u8] }
  reads shift(k : Small) -> u8 { 1u8 << k >> 1u8 }
  reads quot(k : Odd) -> u8 { state.n / k % k }
  reads sign(k : Few) -> bool { !(k < 0i8) }
  reads arrSet(i : Idx) -> [Small; 3] { state.arr.set(i, 4u8) }
  reads lastArr() -> Small { state.arr.last() }
  reads same() -> u8 { u8::from(state.n) }
  reads within(x : u8) -> Option Wide { Wide::new(x) }
  reads exterior() -> u8 { if P { a: 1u8, b: 2u8 }.a == 1u8 then 3u8 else 4u8 }
  reads unused(k : Small) -> u8 { 0u8 }
  reads longAt(i : Idx) -> u64 { state.long[i] + u64::from(state.long.len()) }
  action nested() {
    if state.n > 0u8 { if state.n < 5u8 { if state.n != 3u8 { state.n := 0u8 } } }
    if state.n == 0u8 { let t : Small := 2u8; state.n := t }
  }
  action bump() -> u8 { state.n := state.n + 1u8; 1u8 }
  action callBump() { bump() }
  action place(i : Idx) { state.long[i] := 5u64; state.log[0u8] := 3u8 }
  reads copy() -> S { state }
  action whole() { state := copy() }
  action load() {
    match event {
      Load(b) => { state.big := b }
      _ => { emit Out::Done(state.n) }
    }
  }
}

end UltrastateGraphTest.Utils.Constructs
