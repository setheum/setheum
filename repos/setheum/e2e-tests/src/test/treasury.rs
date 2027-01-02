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

use log::info;
use primitives::Balance;
use setheum_client::{
	account_from_keypair,
	pallets::{
		balances::{BalanceApi, BalanceUserApi},
		staking::StakingApi,
		system::SystemApi,
		treasury::{TreasuryApi, TreasurySudoApi, TreasuryUserApi},
	},
	utility::BlocksApi,
	waiting::{BlockStatus, SetBFTWaiting},
	AsConnection, ConnectionApi, KeyPair, SignedConnection, TxStatus,
};

use crate::{accounts::get_validators_raw_keys, config::setup_test, transfer::setup_for_transfer};

/// Returns current treasury free funds and total issuance.
///
/// Takes two storage reads.
async fn balance_info<C: ConnectionApi + AsConnection>(connection: &C) -> (Balance, Balance) {
	let treasury_balance = connection.get_free_balance(connection.treasury_account().await, None).await;
	let issuance = connection.total_issuance(None).await;
	info!("[+] Treasury balance: {}. Total issuance: {}.", treasury_balance, issuance);

	(treasury_balance, issuance)
}

#[tokio::test]
pub async fn channeling_fee_and_tip() -> anyhow::Result<()> {
	let config = setup_test();
	let (transfer_amount, tip) = (1_000u128, 10_000u128);
	let (connection, to) = setup_for_transfer(config).await;

	// We need to make sure the rest of this test happens during a single era,
	// so that when we check the total issuance we don't have to take into account
	// the tokens minted when an era ends.
	// Therefore, let's wait for when the next era begins, and keep our fingers crossed.
	let active_era = connection.get_active_era(None).await;
	connection.wait_for_era(active_era + 1, BlockStatus::Best).await;

	let (treasury_balance_before, issuance_before) = balance_info(&connection).await;

	let transfer = connection.transfer_keep_alive_with_tip(to, transfer_amount, tip, TxStatus::Finalized).await?;
	let fee = connection.get_tx_fee(transfer).await?;

	let (treasury_balance_after, issuance_after) = balance_info(&connection).await;

	check_issuance(issuance_before, issuance_after);
	check_treasury_balance(treasury_balance_before, treasury_balance_after, fee);

	Ok(())
}

fn check_issuance(issuance_before: Balance, issuance_after: Balance) {
	assert!(issuance_after >= issuance_before, "Unexpectedly {} was burned", issuance_before - issuance_after,);
	let minted = issuance_after - issuance_before;
	assert_eq!(issuance_before, issuance_after, "Unexpectedly {minted} was minted");
}

fn check_treasury_balance(treasury_balance_before: Balance, treasury_balance_after: Balance, fee: Balance) {
	let treasury_balance_diff = treasury_balance_after - (treasury_balance_before + fee);
	assert_eq!(
		treasury_balance_diff, 0,
		"Incorrect amount was channeled to the treasury: before = {}, after = {}, fee = {}",
		treasury_balance_before, treasury_balance_after, fee,
	);
}

#[tokio::test]
pub async fn treasury_access() -> anyhow::Result<()> {
	let config = setup_test();
	let proposer = KeyPair::new(get_validators_raw_keys(config)[0].clone());
	let beneficiary = account_from_keypair(proposer.signer());
	let connection = SignedConnection::new(&config.node, proposer).await;

	let spend_count_before = connection.spend_count(None).await;
	connection.spend_local(10, beneficiary.clone(), TxStatus::Finalized).await?;
	connection.spend_local(100, beneficiary.clone(), TxStatus::Finalized).await?;
	let spend_count_after = connection.spend_count(None).await;

	assert_eq!(spend_count_before + 2, spend_count_after, "Spends have not been created");

	let root_connection = config.create_root_connection().await;
	TreasurySudoApi::void_spend(&root_connection, spend_count_after - 1, TxStatus::Finalized).await?;

	Ok(())
}
