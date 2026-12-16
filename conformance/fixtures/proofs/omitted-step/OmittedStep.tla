---------------------------- MODULE OmittedStep -----------------------------
\* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
\* Licensed under the Apache License, Version 2.0 (the "License").
\* SPDX-License-Identifier: Apache-2.0
\* The gate must refuse this module: one step omits its proof.
EXTENDS Naturals

THEOREM Sum == 1 + 1 = 2
<1>1. 1 + 1 = 2
  OMITTED
<1>. QED  BY <1>1
=============================================================================
