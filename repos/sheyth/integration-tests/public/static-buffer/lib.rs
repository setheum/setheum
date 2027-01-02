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

#[sheyth::contract]
pub mod static_buffer {
    use sheyth::prelude::{
        string::String,
        vec::Vec,
    };

    #[allow(unused_imports)]
    use sheyth::env::BUFFER_SIZE;
    #[sheyth(storage)]
    pub struct StaticBuffer {
        value: bool,
    }

    impl StaticBuffer {
        /// Creates a dummy smart contract.
        #[sheyth(constructor)]
        pub fn new(init_value: bool) -> Self {
            Self { value: init_value }
        }

        /// Sets a default value.
        #[sheyth(constructor)]
        pub fn new_default() -> Self {
            Self::new(Default::default())
        }

        /// Returns the caller of the contract.
        /// Should panic if the buffer size is less than 32 bytes.
        #[sheyth(message)]
        pub fn get_caller(&self) -> AccountId {
            self.env().caller()
        }

        #[sheyth(message)]
        pub fn buffer(&self) -> Result<(u64, u64), String> {
            let buf1 = Vec::<u8>::with_capacity(3);
            let buf2 = Vec::<u64>::with_capacity(1);
            let ptr1 = buf1.as_ptr() as u64;
            let ptr2 = buf2.as_ptr() as u64;
            let align = core::mem::align_of::<Vec<u64>>() as u64;
            let padding = ptr2
                .checked_sub(ptr1)
                .ok_or(String::from("Error during padding calculation"))?;
            Ok((padding, align))
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[sheyth::test]
        #[should_panic(expected = "the output buffer is too small!")]
        fn run_out_buffer_memory() {
            let flipper = StaticBuffer::new(false);
            flipper.get_caller()
        }
    }

    #[cfg(all(test, feature = "e2e-tests"))]
    mod e2e_tests {
        use super::*;
        use sheyth_e2e::ContractsBackend;

        type E2EResult<T> = std::result::Result<T, Box<dyn std::error::Error>>;

        #[sheyth_e2e::test]
        async fn e2e_run_out_of_buffer_memory<Client: E2EBackend>(
            mut client: Client,
        ) -> E2EResult<()> {
            // given
            let mut constructor = StaticBufferRef::new(false);
            let contract = client
                .instantiate("static_buffer", &sheyth_e2e::alice(), &mut constructor)
                .submit()
                .await
                .expect("instantiate failed");
            let call_builder = contract.call_builder::<StaticBuffer>();

            // when
            let get = call_builder.get_caller();
            // then panics if `SHEYTH_STATIC_BUFFER_SIZE` is less than 32 bytes.
            let res = client.call(&sheyth_e2e::bob(), &get).dry_run().await;
            println!("{}", super::BUFFER_SIZE);
            assert!(
                res.is_err(),
                "Buffer size was larger than expected: {}",
                super::BUFFER_SIZE.to_string()
            );

            Ok(())
        }

        #[sheyth_e2e::test]
        async fn buffer<Client: E2EBackend>(mut client: Client) -> E2EResult<()> {
            // given
            let mut constructor = StaticBufferRef::new_default();

            // when
            let contract = client
                .instantiate("static_buffer", &sheyth_e2e::bob(), &mut constructor)
                .submit()
                .await
                .expect("instantiate failed");
            let call_builder = contract.call_builder::<StaticBuffer>();

            // then
            let buffer_call = call_builder.buffer();
            let buffer_call_res =
                client.call(&sheyth_e2e::bob(), &buffer_call).submit().await?;
            let value = buffer_call_res.return_value();
            assert!(value.is_ok());
            let value = value.unwrap();
            let padding = value.0;
            let align = value.1;
            assert_eq!(padding, 8);
            assert_eq!(align, 4);
            Ok(())
        }
    }
}
