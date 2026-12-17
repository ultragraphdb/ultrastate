// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! What the program refuses, and why.

mod busy;
mod frame_error;
mod receive_error;
mod record_error;

pub use busy::Busy;
pub use frame_error::FrameError;
pub use receive_error::ReceiveError;
pub use record_error::RecordError;
