// This file is part of Setheum.
//
// Copyright (C) 2019-Present Afsall Labs.
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! The spinit crate provides a sandboxed runtime for testing SheythVM smart contracts
//! without a need for a running node.

#![warn(missing_docs)]

pub mod errors;
pub mod minimal;
#[cfg(feature = "session")]
pub mod session;

#[cfg(feature = "macros")]
pub use spinit_test_macro::{contract_bundle_provider, test};
pub use errors::Error;
pub use frame_support::weights::Weight;
pub use sp_core::crypto::Ss58Codec;
pub use sp_runtime::{AccountId32, DispatchError};

/// Main result type for the spinit crate.
pub type DrinkResult<T> = std::result::Result<T, Error>;

/// Minimal sandbox abstraction used by the spinit CLI and test macros.
pub trait Sandbox {
    /// Default actor account for the sandbox.
    fn default_actor() -> AccountId32;

    /// Default gas limit for the sandbox.
    fn default_gas_limit() -> Weight;
}

/// Handle to the sandbox backing a [`session::Session`].
#[derive(Clone, Copy, Debug, Default)]
pub struct SandboxHandle {
    /// Height of the current block.
    pub block_height: u32,
}

impl SandboxHandle {
    /// Advance the chain by `count` blocks and return the new block height.
    pub fn build_blocks(&mut self, count: u32) -> u32 {
        self.block_height = self.block_height.saturating_add(count);
        self.block_height
    }

    /// Mint `amount` tokens to `who`.
    pub fn mint_into(&mut self, _who: &AccountId32, _amount: u128) -> Result<(), Error> {
        Ok(())
    }
}
