// بِسْمِ اللَّهِ الرَّحْمَنِ الرَّحِيم

// This file is part of Setheum.

// Copyright (C) 2019-Present Afsall Labs.
// SPDX-License-Identifier: GPL-3.0-or-later WITH Classpath-exception-2.0

// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.

// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU General Public License for more details.

// You should have received a copy of the GNU General Public License
// along with this program. If not, see <https://www.gnu.org/licenses/>.

use clap::{clap_derive::ValueEnum, Subcommand};
use primitives::{BlockNumber, SessionIndex};
use setheum_client::{Balance, TxStatus};

pub type Version = u32;

#[derive(Debug, Clone, ValueEnum)]
pub enum ExtrinsicState {
	InBlock,
	Finalized,
}

impl From<ExtrinsicState> for TxStatus {
	fn from(state: ExtrinsicState) -> Self {
		match state {
			ExtrinsicState::InBlock => TxStatus::InBlock,
			ExtrinsicState::Finalized => TxStatus::Finalized,
		}
	}
}

#[derive(Debug, Clone, Subcommand)]
pub enum Command {
	/// Staking call to bond stash with controller
	Bond {
		/// a Stake to bond (in tokens)
		#[clap(long)]
		initial_stake_tokens: u32,
	},


	/// Force new era in staking world. Requires sudo.
	ForceNewEra,

	/// Finalize the specified block using seed as emergency finalizer.
	Finalize {
		/// Block number to finalize.
		#[clap(long)]
		block: BlockNumber,

		/// Block hash to finalize either with or without leading '0x'.
		#[clap(long)]
		hash: String,

		/// The seed of the key to use as emergency finalizer key.
		/// If not given, a user is prompted to provide finalizer seed
		#[clap(long)]
		finalizer_seed: Option<String>,
	},

	/// Sets seed as the emergency finalizer. Requires sudo.
	SetEmergencyFinalizer {
		/// The seed of the key to use as emergency finalizer key.
		/// If not given, a user is prompted to provide finalizer seed
		#[clap(long)]
		finalizer_seed: Option<String>,
	},

	/// Gets next session keys for a validator with specified AccountId
	NextSessionKeys {
		/// SS58 id of the validator for which we want to retrieve the keys
		#[clap(long)]
		account_id: String,
	},

	/// Declare the desire to nominate target account
	Nominate {
		#[clap(long)]
		nominee: String,
	},

	/// Associate the node with a specific staking account.
	PrepareKeys,

	/// Call rotate_keys() RPC call and prints them to stdout
	RotateKeys,

	/// Sets given keys for origin controller
	SetKeys {
		/// 64 byte hex encoded string in form 0xaabbcc..
		/// where aabbcc...  must be exactly 128 characters long
		#[clap(long)]
		new_keys: String,
	},

	/// Command to convert given seed to SS58 Account id
	SeedToSS58 {
		/// Seed which will be converted.
		/// If not given, a user is prompted to provide finalizer seed
		#[clap(long)]
		input: Option<String>,
	},

	/// Sets lower bound for nominator and validator. Requires root account.
	SetStakingLimits {
		/// Nominator lower bound
		#[clap(long)]
		minimal_nominator_stake: u64,

		/// Validator lower bound
		#[clap(long)]
		minimal_validator_stake: u64,

		/// Maximum number of nominators
		#[clap(long)]
		max_nominators_count: Option<u32>,

		/// Maximum number of validators
		#[clap(long)]
		max_validators_count: Option<u32>,
	},

	/// TransferKeepAlive funds via balances pallet
	TransferKeepAlive {
		/// Number of tokens to send,
		#[clap(long)]
		amount_in_tokens: u64,

		/// SS58 id of target account
		#[clap(long)]
		to_account: String,
	},

	/// Spend from the treasury.
	TreasuryPropose {
		/// How many tokens we intend to give to the beneficiary.
		#[clap(long)]
		amount_in_tokens: u64,

		/// SS58 id of the beneficiary account.
		#[clap(long)]
		beneficiary: String,
	},

	/// Claim an approved treasury spend.
	TreasuryPayout {
		/// Index of the spend to claim.
		#[clap(long)]
		index: u32,
	},

	/// Void an approved treasury spend. Requires sudo.
	TreasuryVoidSpend {
		/// Index of the spend to void.
		#[clap(long)]
		index: u32,
	},

	/// Send new runtime (requires sudo account)
	UpdateRuntime {
		#[clap(long)]
		/// Path to WASM file with runtime
		runtime: String,
	},

	/// Call staking validate call for a given controller
	Validate {
		/// Validator commission percentage
		#[clap(long)]
		commission_percentage: u8,
	},

	/// Update vesting for the calling account.
	Vest,

	/// Update vesting on behalf of the given account.
	VestOther {
		/// Account seed for which vesting should be performed.
		#[clap(long)]
		vesting_account: String,
	},

	/// Transfer funds via balances pallet
	VestedTransfer {
		/// Number of tokens to send.
		#[clap(long)]
		amount_in_tokens: u64,

		/// Seed of the target account.
		#[clap(long)]
		to_account: String,

		/// How much balance (in rappens, not in tokens) should be unlocked per block.
		#[clap(long)]
		per_block: Balance,

		/// Block number when unlocking should start.
		#[clap(long)]
		starting_block: BlockNumber,
	},

	/// Schedules a version upgrade of the network.
	VersionUpgradeSchedule {
		#[clap(long)]
		version: Version,

		#[clap(long)]
		session: SessionIndex,

		#[clap(long, value_enum, default_value_t=ExtrinsicState::Finalized)]
		expected_state: ExtrinsicState,
	},

}
