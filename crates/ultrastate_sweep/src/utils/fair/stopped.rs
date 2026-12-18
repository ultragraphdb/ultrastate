// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The end of a pass that was told to stop.

/// A pass over the graph stopped because the run was aborted or reached its time bound.
pub(super) struct Stopped;
