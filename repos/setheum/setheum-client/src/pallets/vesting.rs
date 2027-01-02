// بِسْمِ اللَّهِ الرَّحْمَنِ الرَّحِيم
// This file is part of Setheum.

// Copyright (C) 2019-Present Afsall Labs.
// SPDX-License-Identifier: Apache-2.0 OR MIT

// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
// 	http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.

// Alternatively, this file is available under the MIT License:
// Permission is hereby granted, free of charge, to any person obtaining a copy
// of this software and associated documentation files (the "Software"), to deal
// in the Software without restriction, including without limitation the rights
// to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
// copies of the Software, and to permit persons to whom the Software is
// furnished to do so, subject to the following conditions:
//
// The above copyright notice and this permission notice shall be included in all
// copies or substantial portions of the Software.
//
// THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
// IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
// FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
// AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
// LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
// OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
// SOFTWARE.

use subxt::utils::MultiAddress;

use crate::{
    api,
    connections::TxInfo,
    setheum_primitives::{
        currency::{CurrencyId, TokenSymbol},
        vesting::VestingSchedule,
    },
    AccountId, Balance, BlockHash, BlockNumber, ConnectionApi, SignedConnectionApi, TxStatus,
};

/// Read only pallet vesting API.
#[async_trait::async_trait]
pub trait VestingApi {
    /// Returns vesting schedules of the given account for the given currency.
    /// * who - an account id
    /// * currency_id - a currency id
    /// * t - optional hash of a block to query state from
    async fn get_vesting(
        &self,
        who: AccountId,
        currency_id: CurrencyId,
        at: Option<BlockHash>,
    ) -> Vec<VestingSchedule<BlockNumber, Balance>>;
}

/// Pallet vesting api.
#[async_trait::async_trait]
pub trait VestingUserApi {
    /// API for claim call.
    async fn claim(&self, currency_id: CurrencyId, status: TxStatus) -> anyhow::Result<TxInfo>;

    /// API for claim_for call.
    async fn claim_for(
        &self,
        currency_id: CurrencyId,
        dest: AccountId,
        status: TxStatus,
    ) -> anyhow::Result<TxInfo>;

    /// API for ested_transfer call.
    async fn vested_transfer(
        &self,
        currency_id: CurrencyId,
        receiver: AccountId,
        schedule: VestingSchedule<BlockNumber, Balance>,
        status: TxStatus,
    ) -> anyhow::Result<TxInfo>;

    /// API for update_vesting_schedules call.
    async fn update_vesting_schedules(
        &self,
        currency_id: CurrencyId,
        who: AccountId,
        schedules: Vec<VestingSchedule<BlockNumber, Balance>>,
        status: TxStatus,
    ) -> anyhow::Result<TxInfo>;

    /// Legacy alias for claim with the native currency.
    async fn vest(&self, status: TxStatus) -> anyhow::Result<TxInfo>;

    /// Legacy alias for claim_for with the native currency.
    async fn vest_other(&self, status: TxStatus, other: AccountId) -> anyhow::Result<TxInfo>;
}

#[async_trait::async_trait]
impl<C: ConnectionApi> VestingApi for C {
    async fn get_vesting(
        &self,
        who: AccountId,
        currency_id: CurrencyId,
        at: Option<BlockHash>,
    ) -> Vec<VestingSchedule<BlockNumber, Balance>> {
        match currency_id {
            CurrencyId::Token(TokenSymbol::SEU) => {
                let addrs = api::storage().vesting().native_vesting_schedules(who);
                self.get_storage_entry(&addrs, at).await.0
            }
            CurrencyId::Token(TokenSymbol::SEUSD) => {
                let addrs = api::storage().vesting().vesting_schedules(who);
                self.get_storage_entry(&addrs, at).await.0
            }
            _ => Vec::new(),
        }
    }
}

#[async_trait::async_trait]
impl<S: SignedConnectionApi> VestingUserApi for S {
    async fn claim(&self, currency_id: CurrencyId, status: TxStatus) -> anyhow::Result<TxInfo> {
        let tx = api::tx().vesting().claim(currency_id);

        self.send_tx(tx, status).await
    }

    async fn claim_for(
        &self,
        currency_id: CurrencyId,
        dest: AccountId,
        status: TxStatus,
    ) -> anyhow::Result<TxInfo> {
        let tx = api::tx()
            .vesting()
            .claim_for(currency_id, MultiAddress::Id(dest));

        self.send_tx(tx, status).await
    }

    async fn vested_transfer(
        &self,
        currency_id: CurrencyId,
        receiver: AccountId,
        schedule: VestingSchedule<BlockNumber, Balance>,
        status: TxStatus,
    ) -> anyhow::Result<TxInfo> {
        let tx = api::tx().vesting().vested_transfer(
            currency_id,
            MultiAddress::Id(receiver),
            schedule,
        );

        self.send_tx(tx, status).await
    }

    async fn update_vesting_schedules(
        &self,
        currency_id: CurrencyId,
        who: AccountId,
        schedules: Vec<VestingSchedule<BlockNumber, Balance>>,
        status: TxStatus,
    ) -> anyhow::Result<TxInfo> {
        let tx = api::tx().vesting().update_vesting_schedules(
            currency_id,
            MultiAddress::Id(who),
            schedules,
        );

        self.send_tx(tx, status).await
    }

    async fn vest(&self, status: TxStatus) -> anyhow::Result<TxInfo> {
        self.claim(CurrencyId::Token(TokenSymbol::SEU), status).await
    }

    async fn vest_other(&self, status: TxStatus, other: AccountId) -> anyhow::Result<TxInfo> {
        self.claim_for(CurrencyId::Token(TokenSymbol::SEU), other, status)
            .await
    }
}
