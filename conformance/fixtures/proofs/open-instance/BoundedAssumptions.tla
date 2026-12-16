------------------------- MODULE BoundedAssumptions -------------------------
\* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
\* Licensed under the Apache License, Version 2.0 (the "License").
\* SPDX-License-Identifier: Apache-2.0
\* Evaluates the assumption of Bounded, at a constant for which it holds.
EXTENDS Bounded

VARIABLE x

Init == x = 0
Stay == UNCHANGED x
=============================================================================
