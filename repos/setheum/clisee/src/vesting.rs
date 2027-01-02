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

use log::{error, info};
use primitives::{Balance, BlockNumber, TOKEN};
use setheum_client::{
	account_from_keypair, keypair_from_string,
	pallets::vesting::VestingUserApi,
	setheum_primitives::{
		currency::{CurrencyId, TokenSymbol},
		vesting::VestingSchedule,
	},
	SignedConnection, TxStatus,
};

/// Delegates to `setheum_client::vest`.
///
/// Vesting is performed for the signer of `connection`.
pub async fn vest(connection: SignedConnection) {
	match connection.vest(TxStatus::Finalized).await {
		Ok(_) => info!("Vesting has succeeded"),
		Err(e) => error!("Vesting has failed with:\n {:?}", e),
	}
}

/// Delegates to `setheum_client::vest_other`.
///
/// Vesting is performed by the signer of `connection` for `vesting_account_seed`.
pub async fn vest_other(connection: SignedConnection, vesting_account_seed: String) {
	let vester = account_from_keypair(keypair_from_string(vesting_account_seed.as_str()).signer());
	match connection.vest_other(TxStatus::Finalized, vester).await {
		Ok(_) => info!("Vesting on behalf has succeeded"),
		Err(e) => error!("Vesting on behalf has failed with:\n {:?}", e),
	}
}

/// Delegates to `setheum_client::vested_transfer`.
///
/// The transfer is performed from the signer of `connection` to `target_seed`.
/// `amount_in_tokens`, `per_block` and `starting_block` corresponds to the fields of
/// `setheum_client::VestingSchedule` struct.
pub async fn vested_transfer(
	connection: SignedConnection,
	target_seed: String,
	amount_in_tokens: u64,
	per_block: Balance,
	starting_block: BlockNumber,
) {
	let receiver = account_from_keypair(keypair_from_string(target_seed.as_str()).signer());
	let locked = amount_in_tokens as Balance * TOKEN;
	let period_count = if per_block == 0 { 0 } else { (locked / per_block) as u32 };
	let schedule = VestingSchedule { start: starting_block, period: 1, period_count, per_period: per_block };
	let currency_id = CurrencyId::Token(TokenSymbol::SEU);
	match connection.vested_transfer(currency_id, receiver, schedule, TxStatus::Finalized).await {
		Ok(_) => info!("Vested transfer has succeeded"),
		Err(e) => error!("Vested transfer has failed with:\n {:?}", e),
	}
}
