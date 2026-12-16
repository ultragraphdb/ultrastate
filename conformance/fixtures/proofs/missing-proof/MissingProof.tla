---------------------------- MODULE MissingProof ----------------------------
\* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
\* Licensed under the Apache License, Version 2.0 (the "License").
\* SPDX-License-Identifier: Apache-2.0
\* The gate must refuse this module: its second theorem has no proof.
EXTENDS Naturals

THEOREM Sum == 1 + 1 = 2
OBVIOUS

THEOREM Larger == 2 + 2 = 4
=============================================================================
