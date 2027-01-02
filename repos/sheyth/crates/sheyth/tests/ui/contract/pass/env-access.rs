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

#[sheyth::contract]
mod contract {
    #[sheyth(storage)]
    pub struct Contract {}

    impl Contract {
        #[sheyth(constructor)]
        pub fn new() -> Self {
            let _ = Self::env().account_id();
            let _ = Self::env().balance();
            let _ = Self::env().block_timestamp();
            let _ = Self::env().block_number();
            let _ = Self::env().caller();
            let _ = Self::env().gas_left();
            let _ = Self::env().minimum_balance();
            let _ = Self::env().transferred_value();
            let _ = Self::env().weight_to_fee(0);
            Self {}
        }

        #[sheyth(message)]
        pub fn message(&self) {
            let _ = self.env().account_id();
            let _ = self.env().balance();
            let _ = self.env().block_timestamp();
            let _ = self.env().block_number();
            let _ = self.env().caller();
            let _ = self.env().gas_left();
            let _ = self.env().minimum_balance();
            let _ = self.env().transferred_value();
            let _ = self.env().weight_to_fee(0);
        }
    }
}

fn main() {}
