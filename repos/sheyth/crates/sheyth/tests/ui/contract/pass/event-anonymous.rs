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

    #[sheyth(event, anonymous)]
    pub struct Event0 {}

    #[sheyth(event, anonymous)]
    pub struct Event1 {
        #[sheyth(topic)]
        arg_1: i8,
    }

    #[sheyth(event, anonymous)]
    pub struct Event2 {
        #[sheyth(topic)]
        arg_1: i8,
        #[sheyth(topic)]
        arg_2: i16,
    }

    #[sheyth(event, anonymous)]
    pub struct Event3 {
        #[sheyth(topic)]
        arg_1: i8,
        #[sheyth(topic)]
        arg_2: i16,
        #[sheyth(topic)]
        arg_3: i32,
    }

    #[sheyth(event, anonymous)]
    pub struct Event4 {
        #[sheyth(topic)]
        arg_1: i8,
        #[sheyth(topic)]
        arg_2: i16,
        #[sheyth(topic)]
        arg_3: i32,
        #[sheyth(topic)]
        arg_4: i64,
    }

    #[sheyth(event, anonymous)]
    pub struct Event5 {
        #[sheyth(topic)]
        arg_1: i8,
        #[sheyth(topic)]
        arg_2: i16,
        #[sheyth(topic)]
        arg_3: i32,
        #[sheyth(topic)]
        arg_4: i64,
        // #[sheyth(topic)] <- Cannot have more than 4 topics by default.
        arg_5: i128,
    }

    impl Contract {
        #[sheyth(constructor)]
        pub fn constructor() -> Self {
            Self::env().emit_event(Event0 {});
            Self::env().emit_event(Event1 { arg_1: 1 });
            Self::env().emit_event(Event2 { arg_1: 1, arg_2: 2 });
            Self::env().emit_event(Event3 {
                arg_1: 1,
                arg_2: 2,
                arg_3: 3,
            });
            Self::env().emit_event(Event4 {
                arg_1: 1,
                arg_2: 2,
                arg_3: 3,
                arg_4: 4,
            });
            Self::env().emit_event(Event5 {
                arg_1: 1,
                arg_2: 2,
                arg_3: 3,
                arg_4: 4,
                arg_5: 5,
            });
            Self {}
        }

        #[sheyth(message)]
        pub fn message(&self) {
            self.env().emit_event(Event0 {});
            self.env().emit_event(Event1 { arg_1: 1 });
            self.env().emit_event(Event2 { arg_1: 1, arg_2: 2 });
            self.env().emit_event(Event3 {
                arg_1: 1,
                arg_2: 2,
                arg_3: 3,
            });
            self.env().emit_event(Event4 {
                arg_1: 1,
                arg_2: 2,
                arg_3: 3,
                arg_4: 4,
            });
            self.env().emit_event(Event5 {
                arg_1: 1,
                arg_2: 2,
                arg_3: 3,
                arg_4: 4,
                arg_5: 5,
            });
        }
    }
}

fn main() {}
