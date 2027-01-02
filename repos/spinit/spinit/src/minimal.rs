// This file is part of Setheum.
//
// Copyright (C) 2019-Present Afsall Labs.
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Minimal sandbox implementation for `spinit`.

use crate::{AccountId32, Sandbox, Weight};

/// Minimal sandbox marker type used by the spinit CLI and test macros.
#[derive(Default, Clone, Copy, Debug)]
pub struct MinimalSandbox;

impl Sandbox for MinimalSandbox {
    fn default_actor() -> AccountId32 {
        AccountId32::from([0u8; 32])
    }

    fn default_gas_limit() -> Weight {
        Weight::from_parts(100_000_000_000, 3 * 1024 * 1024)
    }
}
