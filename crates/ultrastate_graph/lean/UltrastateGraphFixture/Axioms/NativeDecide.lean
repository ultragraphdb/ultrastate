-- Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
--
-- Licensed under the Apache License, Version 2.0 (the "License").
-- SPDX-License-Identifier: Apache-2.0

/-! A theorem proved by `native_decide`, which `lake exe axioms` must refuse,
naming it and the auxiliary axiom `native_decide` declares for it,
`byNativeDecide._native.native_decide.ax_1_1`. Built only by
`scripts/test-lean.sh`, never by `lake build`. -/

namespace UltrastateGraphFixture.Axioms.NativeDecide

/-- Proved by `native_decide`. -/
theorem byNativeDecide : 2 ^ 10 = 1024 := by native_decide

end UltrastateGraphFixture.Axioms.NativeDecide
