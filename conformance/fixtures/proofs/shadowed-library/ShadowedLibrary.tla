-------------------------- MODULE ShadowedLibrary ---------------------------
\* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
\* Licensed under the Apache License, Version 2.0 (the "License").
\* SPDX-License-Identifier: Apache-2.0
\* The gate must refuse this module: TLAPS's own NaturalsInduction, which states no
\* theorem Broken, comes before the one in ../spec.
EXTENDS NaturalsInduction

THEOREM Same == 1 = 2
BY Broken
=============================================================================
