-- Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
--
-- Licensed under the Apache License, Version 2.0 (the "License").
-- SPDX-License-Identifier: Apache-2.0

/-! A theorem proved by `sorry`, which `lake exe axioms` must refuse, naming
it and `sorryAx`. Built only by `scripts/test-lean.sh`, never by `lake build`. -/

namespace UltrastateGraphFixture.Axioms.Sorry

/-- Proved by `sorry`. -/
theorem bySorry : 2 + 2 = 4 := by sorry

end UltrastateGraphFixture.Axioms.Sorry
