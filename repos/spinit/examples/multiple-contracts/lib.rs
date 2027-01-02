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
mod checker {
    use sheyth::{
        env::{
            call::{build_call, ExecutionInput, Selector},
            DefaultEnvironment,
        },
        H160,
    };

    #[sheyth(storage)]
    pub struct Checker {
        contract: H160,
    }

    impl Checker {
        #[sheyth(constructor)]
        pub fn new(contract: H160) -> Self {
            Self { contract }
        }

        #[sheyth(message)]
        pub fn check(&self) -> bool {
            build_call::<DefaultEnvironment>()
                .call(self.contract)
                .exec_input(ExecutionInput::new(Selector::new(sheyth::selector_bytes!(
                    "get"
                ))))
                .returns::<bool>()
                .invoke()
        }
    }
}

#[cfg(test)]
mod tests {
    use std::error::Error;

    use spinit::session::{Session, NO_ARGS, NO_ENDOWMENT};

    #[spinit::contract_bundle_provider]
    enum BundleProvider {}

    #[spinit::test]
    fn contracts_work_correctly(mut session: Session) -> Result<(), Box<dyn Error>> {
        let contract = session.deploy_bundle(
            BundleProvider::Flipper.bundle()?,
            "new",
            &["true"],
            Some([1; 32]),
            NO_ENDOWMENT,
        )?;

        let _checker_contract = session.deploy_bundle(
            BundleProvider::local()?,
            "new",
            &[format!("{:?}", contract)],
            Some([2; 32]),
            NO_ENDOWMENT,
        )?;

        let value: bool = session.call("check", NO_ARGS, NO_ENDOWMENT)??;
        assert!(value);

        Ok(())
    }
}
