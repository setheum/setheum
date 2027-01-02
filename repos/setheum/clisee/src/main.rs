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

use std::env;

use clap::Parser;
use clisee::{
	bond, finalize, force_new_era, next_session_keys, nominate, prepare_keys, prompt_password_hidden, rotate_keys,
	schedule_upgrade, set_emergency_finalizer, set_keys, set_staking_limits, transfer_keep_alive, treasury_payout,
	treasury_propose, treasury_void_spend, update_runtime, validate, vest, vest_other, vested_transfer, Command,
	ConnectionConfig,
};
use log::{error, info};
use setheum_client::{account_from_keypair, keypair_from_string, setbft_keypair_from_string, Pair};

#[derive(Debug, Parser, Clone)]
#[clap(version = "1.0")]
struct Config {
	/// WS endpoint address of the node to connect to
	#[clap(long, default_value = "ws://127.0.0.1:9944")]
	pub node: String,

	/// The seed of the key to use for signing calls.
	/// If not given and the command is not rpc call,
	/// a user is prompted to provide seed
	#[clap(long)]
	pub seed: Option<String>,

	/// Specific command that executes either a signed transaction or is an auxiliary command
	#[clap(subcommand)]
	pub command: Command,
}

fn read_seed(command: &Command, seed: Option<String>) -> String {
	match command {
		Command::Finalize { block: _, hash: _, finalizer_seed: _ }
		| Command::NextSessionKeys { .. }
		| Command::RotateKeys
		| Command::SeedToSS58 { .. } => read_secret(seed, "Provide seed for the signer account:"),
		_ => read_secret(seed, "Provide seed for the signer account:"),
	}
}

fn read_secret(secret: Option<String>, message: &str) -> String {
	match secret {
		Some(secret) => secret,
		None => match prompt_password_hidden(message) {
			Ok(secret) => secret,
			Err(e) => {
				error!("Failed to parse prompt with error {:?}! Exiting.", e);
				std::process::exit(1);
			},
		},
	}
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
	init_env();

	let Config { node, seed, command } = Config::parse();

	let seed = read_seed(&command, seed);
	let cfg = ConnectionConfig::new(node, seed.clone());
	match command {
		Command::PrepareKeys => prepare_keys(cfg.get_root_connection().await).await?,
		Command::Bond { initial_stake_tokens } => bond(cfg.get_signed_connection().await, initial_stake_tokens).await,
		Command::Finalize { block, hash, finalizer_seed } => {
			let finalizer_seed = read_secret(finalizer_seed, "Provide finalizer seed:");
			let finalizer = setbft_keypair_from_string(&finalizer_seed);
			finalize(cfg.get_connection().await, block, hash, finalizer).await;
		},
		Command::SetEmergencyFinalizer { finalizer_seed } => {
			let finalizer_seed = read_secret(finalizer_seed, "Provide finalizer seed:");
			let finalizer = setbft_keypair_from_string(&finalizer_seed);
			let finalizer = account_from_keypair(&finalizer);
			set_emergency_finalizer(cfg.get_root_connection().await, finalizer).await;
		},
		Command::SetKeys { new_keys } => set_keys(cfg.get_signed_connection().await, new_keys).await,
		Command::Validate { commission_percentage } => {
			validate(cfg.get_signed_connection().await, commission_percentage).await
		},
		Command::TransferKeepAlive { amount_in_tokens, to_account } => {
			transfer_keep_alive(cfg.get_signed_connection().await, amount_in_tokens, to_account).await
		},
		Command::TreasuryPropose { amount_in_tokens, beneficiary } => {
			treasury_propose(cfg.get_signed_connection().await, amount_in_tokens, beneficiary).await
		},
		Command::TreasuryPayout { index } => treasury_payout(cfg.get_signed_connection().await, index).await,
		Command::TreasuryVoidSpend { index } => treasury_void_spend(cfg.get_root_connection().await, index).await,
		Command::RotateKeys => rotate_keys(cfg.get_connection().await).await,
		Command::NextSessionKeys { account_id } => next_session_keys(cfg.get_connection().await, account_id).await,
		Command::SetStakingLimits {
			minimal_nominator_stake,
			minimal_validator_stake,
			max_nominators_count,
			max_validators_count,
		} => {
			set_staking_limits(
				cfg.get_root_connection().await,
				minimal_nominator_stake,
				minimal_validator_stake,
				max_nominators_count,
				max_validators_count,
			)
			.await
		},
		Command::ForceNewEra => {
			force_new_era(cfg.get_root_connection().await).await;
		},
		Command::SeedToSS58 { input } => {
			let input = read_secret(input, "Provide seed:");
			info!("SS58 Address: {}", keypair_from_string(&input).signer().public().to_string())
		},
		Command::UpdateRuntime { runtime } => update_runtime(cfg.get_root_connection().await, runtime).await,
		Command::Vest => vest(cfg.get_signed_connection().await).await,
		Command::VestOther { vesting_account } => vest_other(cfg.get_signed_connection().await, vesting_account).await,
		Command::VestedTransfer { to_account, amount_in_tokens, per_block, starting_block } => {
			vested_transfer(cfg.get_signed_connection().await, to_account, amount_in_tokens, per_block, starting_block)
				.await
		},
		Command::Nominate { nominee } => nominate(cfg.get_signed_connection().await, nominee).await,
		Command::VersionUpgradeSchedule { version, session: session_for_upgrade, expected_state } => {
			match schedule_upgrade(cfg.get_root_connection().await, version, session_for_upgrade, expected_state).await
			{
				Ok(_) => {},
				Err(why) => error!("Unable to schedule an upgrade {:?}", why),
			}
		},

	}
	Ok(())
}

fn init_env() {
	if env::var(env_logger::DEFAULT_FILTER_ENV).is_err() {
		env::set_var(env_logger::DEFAULT_FILTER_ENV, "info");
	}
	env_logger::init();
}
