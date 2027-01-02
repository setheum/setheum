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

#![cfg_attr(not(feature = "std"), no_std)]

#[sheyth::event]
/// EventExternal docs
pub struct EventExternal {
    f1: bool,
    /// f2 docs
    #[sheyth(topic)]
    f2: u32,
}

#[sheyth::contract]
mod contract {
    #[sheyth(storage)]
    pub struct Contract {}

    #[sheyth(event)]
    /// EventInline docs
    pub struct EventInline {
        #[sheyth(topic)]
        f3: bool,
        /// f4 docs
        f4: u32,
    }

    impl Contract {
        #[sheyth(constructor)]
        pub fn new(_x: u8) -> Self {
            Self {}
        }
    }

    impl Contract {
        #[sheyth(message)]
        pub fn get_value(&self) -> u32 {
            42
        }
    }
}

#[cfg(test)]
mod tests {
    fn generate_metadata() -> sheyth_metadata::SheythProject {
        extern "Rust" {
            fn __sheyth_generate_metadata() -> sheyth_metadata::SheythProject;
        }

        unsafe { __sheyth_generate_metadata() }
    }

    #[test]
    fn collects_all_events() {
        let metadata = generate_metadata();

        assert_eq!(metadata.spec().events().len(), 2);

        let event_external = metadata
            .spec()
            .events()
            .iter()
            .find(|e| e.label() == "EventExternal")
            .expect("EventExternal should be present");

        assert_eq!(event_external.docs(), &["EventExternal docs"]);
        assert_eq!(event_external.args().len(), 2);

        let arg_f2 = event_external
            .args()
            .iter()
            .find(|a| a.label() == "f2")
            .expect("f2 should be present");
        assert_eq!(arg_f2.docs(), &["f2 docs"]);
        assert!(arg_f2.indexed());

        let event_inline = metadata
            .spec()
            .events()
            .iter()
            .find(|e| e.label() == "EventInline")
            .expect("EventInline should be present");

        assert_eq!(event_inline.docs(), &["EventInline docs"]);
        assert_eq!(event_inline.args().len(), 2);

        let arg_f4 = event_inline
            .args()
            .iter()
            .find(|a| a.label() == "f4")
            .expect("f4 should be present");
        assert_eq!(arg_f4.docs(), &["f4 docs"]);
        assert!(!arg_f4.indexed());
    }
}
