-- Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
--
-- Licensed under the Apache License, Version 2.0 (the "License").
-- SPDX-License-Identifier: Apache-2.0
import UltrastateGraph.Core.Domain

/-! Tests of domains and their representations. -/

namespace UltrastateGraphTest.Core.DomainTest

open UltrastateGraph.Core

/-- A group's size: 1 to 7, odd. -/
def groupSize : Domain :=
  { name := "GroupSize", lo := 1, hi := 7, pred := .cmp .eq (.rem (.var "x") 2) (.lit 1) }

-- Printed as a `u8`, it accepts exactly 1, 3, 5 and 7 of all 256 values.
#guard groupSize.rep? == some .u8
#guard (List.range 256).filter (fun (i : Nat) => groupSize.mem i) == [1, 3, 5, 7]
#guard groupSize.values == [1, 3, 5, 7]
#guard groupSize.refusal.isNone
example : groupSize.mem 5 = true := by decide

-- The narrowest representation of each pair of bounds.
#guard Rep.narrowest 0 255 == some .u8
#guard Rep.narrowest 0 256 == some .u16
#guard Rep.narrowest (-1) 127 == some .i8
#guard Rep.narrowest (-129) 0 == some .i16
#guard Rep.narrowest 0 (2 ^ 64 - 1) == some .u64
#guard Rep.narrowest 0 (2 ^ 64) == none
#guard Rep.narrowest (-(2 ^ 63) - 1) 0 == none
#guard Rep.u8.within .u16 && !Rep.u16.within .u8 && !Rep.u8.within .i8

-- A domain is refused for bounds out of order, a variable other than `x`,
-- a remainder by zero, or bounds no Rust integer type holds.
#guard ({ name := "D", lo := 2, hi := 1 } : Domain).refusal.isSome
#guard ({ name := "D", lo := 0, hi := 9, pred := .cmp .lt (.var "y") (.lit 3) } : Domain).refusal.isSome
#guard ({ name := "D", lo := 0, hi := 9, pred := .cmp .eq (.rem (.var "x") 0) (.lit 0) } : Domain).refusal.isSome
#guard ({ name := "D", lo := 0, hi := 2 ^ 64 } : Domain).refusal.isSome

end UltrastateGraphTest.Core.DomainTest
