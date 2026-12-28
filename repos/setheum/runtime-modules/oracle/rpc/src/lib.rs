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

use jsonrpsee::{
	core::RpcResult,
	proc_macros::rpc,
	types::error::ErrorObject,
};
pub use module_oracle_runtime_api::OracleApi as OracleRuntimeApi;
use sp_api::ProvideRuntimeApi;
use sp_blockchain::HeaderBackend;
use sp_runtime::codec::Codec;
use sp_runtime::traits::Block as BlockT;
use std::sync::Arc;

#[rpc(client, server)]
pub trait OracleApi<BlockHash, DataProviderId, CurrencyId, TimeStampedPrice> {
	#[method(name = "oracle_getValue")]
	fn get_value(
		&self,
		provider_id: DataProviderId,
		key: CurrencyId,
		at: Option<BlockHash>,
	) -> RpcResult<Option<TimeStampedPrice>>;

	#[method(name = "oracle_getAllValues")]
	fn get_all_values(
		&self,
		provider_id: DataProviderId,
		at: Option<BlockHash>,
	) -> RpcResult<Vec<(CurrencyId, Option<TimeStampedPrice>)>>;
}

pub struct Oracle<C, B> {
	client: Arc<C>,
	_marker: std::marker::PhantomData<B>,
}

impl<C, B> Oracle<C, B> {
	pub fn new(client: Arc<C>) -> Self {
		Self { client, _marker: Default::default() }
	}
}

impl<C, Block, DataProviderId, CurrencyId, TimeStampedPrice>
	OracleApiServer<Block::Hash, DataProviderId, CurrencyId, TimeStampedPrice> for Oracle<C, Block>
where
	Block: BlockT,
	C: Send + Sync + 'static + ProvideRuntimeApi<Block> + HeaderBackend<Block>,
	C::Api: OracleRuntimeApi<Block, DataProviderId, CurrencyId, TimeStampedPrice>,
	DataProviderId: Codec + Send + Sync + 'static,
	CurrencyId: Codec + Send + Sync + 'static,
	TimeStampedPrice: Codec + Send + Sync + 'static,
{
	fn get_value(
		&self,
		provider_id: DataProviderId,
		key: CurrencyId,
		at: Option<Block::Hash>,
	) -> RpcResult<Option<TimeStampedPrice>> {
		let api = self.client.runtime_api();
		let at = at.unwrap_or_else(|| self.client.info().best_hash);
		api.get_value(at, provider_id, key)
			.map_err(|e| ErrorObject::owned(1, "Runtime error", Some(format!("{:?}", e))))
	}

	fn get_all_values(
		&self,
		provider_id: DataProviderId,
		at: Option<Block::Hash>,
	) -> RpcResult<Vec<(CurrencyId, Option<TimeStampedPrice>)>> {
		let api = self.client.runtime_api();
		let at = at.unwrap_or_else(|| self.client.info().best_hash);
		api.get_all_values(at, provider_id)
			.map_err(|e| ErrorObject::owned(1, "Runtime error", Some(format!("{:?}", e))))
	}
}
