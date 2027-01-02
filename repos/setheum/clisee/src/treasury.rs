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

use primitives::{Balance, TOKEN};
use setheum_client::{
	pallets::treasury::{TreasurySudoApi, TreasuryUserApi},
	AccountId, RootConnection, SignedConnection, TxStatus,
};

/// Delegates to `setheum_client::TreasuryUserApi::spend_local`.
pub async fn propose(connection: SignedConnection, amount_in_tokens: u64, beneficiary: String) {
	let beneficiary = beneficiary.parse::<AccountId>().expect("Address should be valid");
	let endowment = amount_in_tokens as Balance * TOKEN;

	connection.propose_spend(endowment, beneficiary, TxStatus::Finalized).await.unwrap();
}

/// Claims an approved treasury spend.
pub async fn payout(connection: SignedConnection, index: u32) {
	connection.payout(index, TxStatus::Finalized).await.unwrap();
}

/// Voids an approved treasury spend. Requires sudo.
pub async fn void_spend(connection: RootConnection, index: u32) {
	TreasurySudoApi::void_spend(&connection, index, TxStatus::Finalized).await.unwrap();
}
