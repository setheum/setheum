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

use setheum_client::{
	pallets::setbft::{SetBFTApi, SetBFTSudoApi},
	waiting::{BlockStatus, WaitingExt},
	AsConnection, Pair, SetBFTKeyPair, TxStatus,
};

use crate::config::setup_test;

#[tokio::test]
async fn set_emergency_finalizer_test() -> anyhow::Result<()> {
	let config = setup_test();
	let (finalizer, _seed) = SetBFTKeyPair::generate();
	let public = finalizer.public().0;
	let root = config.create_root_connection().await;
	let current_finalizer = root.as_connection().emergency_finalizer(None).await;

	assert_ne!(current_finalizer, Some(public));

	root.set_emergency_finalizer(finalizer.public().into(), TxStatus::Finalized).await?;
	root.wait_for_n_sessions(2, BlockStatus::Finalized).await;

	let current_finalizer = root.as_connection().emergency_finalizer(None).await;
	assert_eq!(current_finalizer, Some(public));
	Ok(())
}
