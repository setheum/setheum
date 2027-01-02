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
pub mod give_me {
    /// No storage is needed for this simple contract.
    #[sheyth(storage)]
    pub struct GiveMe {}

    impl GiveMe {
        /// Creates a new instance of this contract.
        #[sheyth(constructor, payable)]
        pub fn new() -> Self {
            Self {}
        }

        /// Transfers `value` amount of tokens to the caller.
        ///
        /// # Errors
        ///
        /// - Panics in case the requested transfer exceeds the contract balance.
        /// - Panics in case the requested transfer would have brought this contract's
        ///   balance below the minimum balance (i.e. the chain's existential deposit).
        /// - Panics in case the transfer failed for another reason.
        #[sheyth(message)]
        pub fn give_me(&mut self, value: Balance) {
            sheyth::env::debug_println!("requested value: {}", value);
            sheyth::env::debug_println!("contract balance: {}", self.env().balance());

            assert!(value <= self.env().balance(), "insufficient funds!");

            if self.env().transfer(self.env().caller(), value).is_err() {
                panic!(
                    "requested transfer failed. this can be the case if the contract does not\
                     have sufficient free funds or if the transfer would have brought the\
                     contract's balance below minimum balance."
                )
            }
        }

        /// Asserts that the token amount sent as payment with this call
        /// is exactly `10`. This method will fail otherwise, and the
        /// transaction would then be reverted.
        ///
        /// # Note
        ///
        /// The method needs to be annotated with `payable`; only then it is
        /// allowed to receive value as part of the call.
        #[sheyth(message, payable, selector = 0xCAFEBABE)]
        pub fn was_it_ten(&self) {
            sheyth::env::debug_println!(
                "received payment: {}",
                self.env().transferred_value()
            );
            assert!(self.env().transferred_value() == 10, "payment was not ten");
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[sheyth::test]
        fn transfer_works() {
            // given
            let contract_balance = 100;
            let accounts = default_accounts();
            let mut give_me = create_contract(contract_balance);

            // when
            set_sender(accounts.eve);
            set_balance(accounts.eve, 0);
            give_me.give_me(80);

            // then
            assert_eq!(get_balance(accounts.eve), 80);
        }

        #[sheyth::test]
        #[should_panic(expected = "insufficient funds!")]
        fn transfer_fails_insufficient_funds() {
            // given
            let contract_balance = 100;
            let accounts = default_accounts();
            let mut give_me = create_contract(contract_balance);

            // when
            set_sender(accounts.eve);
            give_me.give_me(120);

            // then
            // `give_me` must already have panicked here
        }

        #[sheyth::test]
        fn test_transferred_value() {
            use sheyth::codegen::Env;
            // given
            let accounts = default_accounts();
            let give_me = create_contract(100);
            let contract_account = give_me.env().account_id();

            // when
            // Push the new execution context which sets initial balances and
            // sets Eve as the caller
            set_balance(accounts.eve, 100);
            set_balance(contract_account, 0);
            set_sender(accounts.eve);

            // then
            // we use helper macro to emulate method invocation coming with payment,
            // and there must be no panic
            sheyth::env::pay_with_call!(give_me.was_it_ten(), 10);

            // and
            // balances should be changed properly
            let contract_new_balance = get_balance(contract_account);
            let caller_new_balance = get_balance(accounts.eve);

            assert_eq!(caller_new_balance, 100 - 10);
            assert_eq!(contract_new_balance, 10);
        }

        #[sheyth::test]
        #[should_panic(expected = "payment was not ten")]
        fn test_transferred_value_must_fail() {
            // given
            let accounts = default_accounts();
            let give_me = create_contract(100);

            // when
            // Push the new execution context which sets Eve as caller and
            // the `mock_transferred_value` as the value which the contract
            // will see as transferred to it.
            set_sender(accounts.eve);
            sheyth::env::test::set_value_transferred::<sheyth::env::DefaultEnvironment>(13);

            // then
            give_me.was_it_ten();
        }

        /// Creates a new instance of `GiveMe` with `initial_balance`.
        ///
        /// Returns the `contract_instance`.
        fn create_contract(initial_balance: Balance) -> GiveMe {
            let accounts = default_accounts();
            set_sender(accounts.alice);
            set_balance(contract_id(), initial_balance);
            GiveMe::new()
        }

        fn contract_id() -> AccountId {
            sheyth::env::test::callee::<sheyth::env::DefaultEnvironment>()
        }

        fn set_sender(sender: AccountId) {
            sheyth::env::test::set_caller::<sheyth::env::DefaultEnvironment>(sender);
        }

        fn default_accounts(
        ) -> sheyth::env::test::DefaultAccounts<sheyth::env::DefaultEnvironment> {
            sheyth::env::test::default_accounts::<sheyth::env::DefaultEnvironment>()
        }

        fn set_balance(account_id: AccountId, balance: Balance) {
            sheyth::env::test::set_account_balance::<sheyth::env::DefaultEnvironment>(
                account_id, balance,
            )
        }

        fn get_balance(account_id: AccountId) -> Balance {
            sheyth::env::test::get_account_balance::<sheyth::env::DefaultEnvironment>(
                account_id,
            )
            .expect("Cannot get account balance")
        }
    }

    #[cfg(all(test, feature = "e2e-tests"))]
    mod e2e_tests {
        use super::*;
        use sheyth_e2e::{
            ChainBackend,
            ContractsBackend,
        };

        type E2EResult<T> = std::result::Result<T, Box<dyn std::error::Error>>;

        #[sheyth_e2e::test]
        async fn e2e_sending_value_to_give_me_must_fail<Client: E2EBackend>(
            mut client: Client,
        ) -> E2EResult<()> {
            // given
            let mut constructor = GiveMeRef::new();
            let contract = client
                .instantiate("contract_transfer", &sheyth_e2e::alice(), &mut constructor)
                .value(1000)
                .submit()
                .await
                .expect("instantiate failed");
            let mut call_builder = contract.call_builder::<GiveMe>();

            // when
            let transfer = call_builder.give_me(120);

            let call_res = client
                .call(&sheyth_e2e::bob(), &transfer)
                .value(10)
                .submit()
                .await;

            // then
            if let Err(sheyth_e2e::Error::CallDryRun(dry_run)) = call_res {
                assert!(dry_run.debug_message.contains("paid an unpayable message"))
            } else {
                panic!("Paying an unpayable message should fail")
            }
            Ok(())
        }

        #[sheyth_e2e::test]
        async fn e2e_contract_must_transfer_value_to_sender<Client: E2EBackend>(
            mut client: Client,
        ) -> E2EResult<()> {
            // given
            let mut constructor = GiveMeRef::new();
            let contract = client
                .instantiate("contract_transfer", &sheyth_e2e::bob(), &mut constructor)
                .value(1337)
                .submit()
                .await
                .expect("instantiate failed");
            let mut call_builder = contract.call_builder::<GiveMe>();

            let balance_before: Balance = client
                .free_balance(contract.account_id.clone())
                .await
                .expect("getting balance failed");

            // when
            let transfer = call_builder.give_me(120);

            let call_res = client
                .call(&sheyth_e2e::eve(), &transfer)
                .submit()
                .await
                .expect("call failed");

            // then
            assert!(call_res.debug_message().contains("requested value: 120\n"));

            let balance_after: Balance = client
                .free_balance(contract.account_id.clone())
                .await
                .expect("getting balance failed");
            assert_eq!(balance_before - balance_after, 120);

            Ok(())
        }
    }
}
