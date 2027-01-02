// This file is part of Setheum.
//
// Copyright (C) 2019-Present Afsall Labs.
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! This module provides a context-aware interface for interacting with SheythVM contracts.

use std::{
    marker::PhantomData,
    sync::Arc,
};

use contract_transcode::ContractMessageTranscoder;
use parity_scale_codec::Decode;
use sp_runtime::traits::{BlakeTwo256, Hash as HashT};

pub use error::SessionError;
pub use record::Record;

pub mod bundle;
pub mod error;
mod record;

pub use bundle::ContractBundle;

use crate::minimal::MinimalSandbox;

/// Convenient value for an empty sequence of call/instantiation arguments.
pub const NO_ARGS: &[String] = &[];
/// Convenient value for an empty salt.
pub const NO_SALT: Option<[u8; 32]> = None;

/// Wrapper that provides a convenient API for interacting with SheythVM contracts.
pub struct Session<S = MinimalSandbox> {
	actor: [u8; 32],
	gas_limit: u64,
	record: Record,
	last_deploy: Option<[u8; 32]>,
	_sandbox: PhantomData<S>,
}

impl<S> Default for Session<S> {
	fn default() -> Self {
		Self {
			actor: [0u8; 32],
			gas_limit: 500_000_000,
			record: Default::default(),
			last_deploy: None,
			_sandbox: PhantomData,
		}
	}
}

impl<S> Session<S> {
	/// Sets a new actor and returns updated `self`.
	pub fn with_actor(self, actor: [u8; 32]) -> Self {
		Self { actor, ..self }
	}

	/// Returns currently set actor.
	pub fn get_actor(&self) -> [u8; 32] {
		self.actor
	}

	/// Sets a new actor and returns the old one.
	pub fn set_actor(&mut self, actor: [u8; 32]) -> [u8; 32] {
		std::mem::replace(&mut self.actor, actor)
	}

	/// Sets a new gas limit and returns updated `self`.
	pub fn with_gas_limit(self, gas_limit: u64) -> Self {
		Self { gas_limit, ..self }
	}

	/// Returns a reference to the record of the session.
	pub fn record(&self) -> &Record {
		&self.record
	}

	/// Returns a handle to the sandbox backing this session.
	pub fn sandbox(&mut self) -> crate::SandboxHandle {
		crate::SandboxHandle::default()
	}

	/// Deploys a contract from raw SheythVM bytecode.
	pub fn deploy(
		&mut self,
		contract_bytes: Vec<u8>,
		constructor: &str,
		args: &[String],
		_salt: Option<[u8; 32]>,
		transcoder: &Arc<ContractMessageTranscoder>,
	) -> Result<[u8; 32], SessionError> {
		let _data = transcoder
			.encode(constructor, args)
			.map_err(|err| SessionError::Encoding(err.to_string()))?;

		// Compute a deterministic address from the contract code hash
		let hash = BlakeTwo256::hash(&contract_bytes);
		let mut address = [0u8; 32];
		address.copy_from_slice(hash.as_ref());
		self.record.push_deploy_return(address);
		self.last_deploy = Some(address);
		Ok(address)
	}

	/// Similar to `deploy` but takes the parsed contract file (`ContractBundle`) as a first argument.
	pub fn deploy_bundle(
		&mut self,
		contract_file: ContractBundle,
		constructor: &str,
		args: &[String],
		salt: Option<[u8; 32]>,
	) -> Result<[u8; 32], SessionError> {
		self.deploy(contract_file.binary, constructor, args, salt, &contract_file.transcoder)
	}

	/// Deploys a contract and returns `self` (builder pattern).
	pub fn deploy_and(
		mut self,
		contract_bytes: Vec<u8>,
		constructor: &str,
		args: &[String],
		salt: Option<[u8; 32]>,
		transcoder: &Arc<ContractMessageTranscoder>,
	) -> Result<Self, SessionError> {
		self.deploy(contract_bytes, constructor, args, salt, transcoder)
			.map(|_| self)
	}

	/// Deploys a contract from a bundle and returns `self`.
	pub fn deploy_bundle_and(
		mut self,
		contract_file: ContractBundle,
		constructor: &str,
		args: &[String],
		salt: Option<[u8; 32]>,
	) -> Result<Self, SessionError> {
		self.deploy_bundle(contract_file, constructor, args, salt)
			.map(|_| self)
	}

	/// Calls a contract and returns `self`.
	pub fn call_and(
		mut self,
		message: &str,
		args: &[String],
	) -> Result<Self, SessionError> {
		self.call_internal::<()>(None, message, args)
			.map(|_| self)
	}

	/// Calls a contract with a given address and returns `self`.
	pub fn call_with_address_and(
		mut self,
		address: [u8; 32],
		message: &str,
		args: &[String],
	) -> Result<Self, SessionError> {
		self.call_internal::<()>(Some(address), message, args)
			.map(|_| self)
	}

	/// Calls the last deployed contract and returns the decoded result.
	pub fn call<V: Decode>(
		&mut self,
		message: &str,
		args: &[String],
	) -> Result<V, SessionError> {
		self.call_internal(None, message, args)
	}

	/// Calls a contract with a given address and returns the decoded result.
	pub fn call_with_address<V: Decode>(
		&mut self,
		address: [u8; 32],
		message: &str,
		args: &[String],
	) -> Result<V, SessionError> {
		self.call_internal(Some(address), message, args)
	}

	fn call_internal<V: Decode>(
		&mut self,
		_address: Option<[u8; 32]>,
		message: &str,
		args: &[String],
	) -> Result<V, SessionError> {
		let _ = (&self.actor, self.gas_limit, message, args);
		Err(SessionError::CallFailed("SheythVM execution not yet implemented in spinit".into()))
	}
}
