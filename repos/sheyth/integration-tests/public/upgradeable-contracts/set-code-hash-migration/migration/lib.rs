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

#![cfg_attr(not(feature = "std"), no_std, no_main)]
#![allow(clippy::new_without_default)]

#[sheyth::contract]
pub mod incrementer {

    /// Storage struct matches exactly that of the original `incrementer` contract, from
    /// which we are migrating.
    #[sheyth(storage)]
    pub struct Incrementer {
        count: u32,
    }

    #[sheyth::storage_item]
    pub struct IncrementerNew {
        count: u64,
        inc_by: u8,
    }

    impl Incrementer {
        /// Creates a new counter smart contract initialized with the given base value.
        ///
        /// # Note
        ///
        /// When upgrading using the `set_code_hash` workflow we only need to point to a
        /// contract's uploaded code hash, **not** an instantiated contract's
        /// `AccountId`.
        ///
        /// Because of this we will never actually call the constructor of this contract.
        #[sheyth(constructor)]
        pub fn new() -> Self {
            unreachable!(
                "Constructors are not called when upgrading using `set_code_hash`."
            )
        }

        /// Run the migration to the data layout for the upgraded contract.
        /// Once the storage migration has successfully completed, the contract will be
        /// upgraded to the supplied code hash.
        ///
        /// In a production contract you would do some authorization here!
        ///
        /// # Note
        ///
        /// This function necessarily accepts a `&self` instead of a `&mut self` because
        /// we are modifying storage directly for the migration.
        ///
        /// The `self` in `&mut self` is the original `Incrementer` storage struct, and
        /// would be implicitly written to storage following the function execution,
        /// overwriting the migrated storage.
        #[sheyth(message)]
        pub fn migrate(&self, inc_by: u8, code_hash: Hash) {
            let incrementer_new = IncrementerNew {
                count: self.count as u64,
                inc_by,
            };

            // overwrite the original storage struct with the migrated storage struct,
            // which has a layout compatible with the new contract code.
            const STORAGE_KEY: u32 =
                <Incrementer as sheyth::storage::traits::StorageKey>::KEY;
            sheyth::env::set_contract_storage(&STORAGE_KEY, &incrementer_new);

            sheyth::env::set_code_hash::<<Self as sheyth::env::ContractEnv>::Env>(&code_hash)
                .unwrap_or_else(|err| {
                    panic!("Failed to `set_code_hash` to {code_hash:?} due to {err:?}")
                })
        }
    }
}
