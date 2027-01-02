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
pub mod sr25519_verification {
    #[sheyth(storage)]
    #[derive(Default)]
    pub struct Sr25519Verification {}

    impl Sr25519Verification {
        /// Creates a new sr25519 verification smart contract initialized with the given
        /// value.
        #[sheyth(constructor)]
        pub fn new() -> Self {
            Self {}
        }

        /// Dummy method to satisfy constaint of more than 0 messages per contract.
        #[sheyth(message)]
        pub fn foobar(&self) {
            sheyth::env::debug_println!("foobar - this method does nothing");
        }
    }

    #[cfg(test)]
    mod tests {

        #[sheyth::test]
        fn test_sr25519_verify_valid() {
            // "<Bytes>hello<Bytes>" as bytes
            let message: [u8; 49] = [
                60, 66, 121, 116, 101, 115, 62, 48, 120, 52, 54, 102, 98, 55, 52, 48, 56,
                100, 52, 102, 50, 56, 53, 50, 50, 56, 102, 52, 97, 102, 53, 49, 54, 101,
                97, 50, 53, 56, 53, 49, 98, 60, 47, 66, 121, 116, 101, 115, 62,
            ];
            // alice
            let public_key: [u8; 32] = [
                212, 53, 147, 199, 21, 253, 211, 28, 97, 20, 26, 189, 4, 169, 159, 214,
                130, 44, 133, 88, 133, 76, 205, 227, 154, 86, 132, 231, 165, 109, 162,
                125,
            ];
            // alice's signature of the message
            let signature: [u8; 64] = [
                10, 125, 162, 182, 49, 112, 76, 220, 254, 147, 199, 64, 228, 18, 23, 185,
                172, 102, 122, 12, 135, 85, 216, 218, 26, 130, 50, 219, 82, 127, 72, 124,
                135, 231, 128, 210, 237, 193, 137, 106, 235, 107, 27, 239, 11, 199, 195,
                141, 157, 242, 19, 91, 99, 62, 171, 139, 251, 23, 119, 232, 47, 173, 58,
                143,
            ];
            let result = sheyth::env::sr25519_verify(&signature, &message, &public_key);
            assert_eq!(result, Ok(()));
        }

        #[sheyth::test]
        fn test_sr25519_verify_invalid_public_key() {
            // "<Bytes>hello<Bytes>" as bytes
            let message: [u8; 49] = [
                60, 66, 121, 116, 101, 115, 62, 48, 120, 52, 54, 102, 98, 55, 52, 48, 56,
                100, 52, 102, 50, 56, 53, 50, 50, 56, 102, 52, 97, 102, 53, 49, 54, 101,
                97, 50, 53, 56, 53, 49, 98, 60, 47, 66, 121, 116, 101, 115, 62,
            ];
            // alice - off by 1 at start
            let public_key: [u8; 32] = [
                213, 53, 147, 199, 21, 253, 211, 28, 97, 20, 26, 189, 4, 169, 159, 214,
                130, 44, 133, 88, 133, 76, 205, 227, 154, 86, 132, 231, 165, 109, 162,
                125,
            ];
            // alice's signature of the message
            let signature: [u8; 64] = [
                10, 125, 162, 182, 49, 112, 76, 220, 254, 147, 199, 64, 228, 18, 23, 185,
                172, 102, 122, 12, 135, 85, 216, 218, 26, 130, 50, 219, 82, 127, 72, 124,
                135, 231, 128, 210, 237, 193, 137, 106, 235, 107, 27, 239, 11, 199, 195,
                141, 157, 242, 19, 91, 99, 62, 171, 139, 251, 23, 119, 232, 47, 173, 58,
                143,
            ];
            let result = sheyth::env::sr25519_verify(&signature, &message, &public_key);
            assert_eq!(
                result,
                Err(sheyth::env::ReturnErrorCode::Sr25519VerifyFailed.into())
            );
        }

        #[sheyth::test]
        fn test_sr25519_verify_invalid_message() {
            // "<Bytes>hello<Bytes>" as bytes - off by 1 at start
            let message: [u8; 49] = [
                61, 66, 121, 116, 101, 115, 62, 48, 120, 52, 54, 102, 98, 55, 52, 48, 56,
                100, 52, 102, 50, 56, 53, 50, 50, 56, 102, 52, 97, 102, 53, 49, 54, 101,
                97, 50, 53, 56, 53, 49, 98, 60, 47, 66, 121, 116, 101, 115, 62,
            ];
            // alice
            let public_key: [u8; 32] = [
                212, 53, 147, 199, 21, 253, 211, 28, 97, 20, 26, 189, 4, 169, 159, 214,
                130, 44, 133, 88, 133, 76, 205, 227, 154, 86, 132, 231, 165, 109, 162,
                125,
            ];
            // alice's signature of the message
            let signature: [u8; 64] = [
                10, 125, 162, 182, 49, 112, 76, 220, 254, 147, 199, 64, 228, 18, 23, 185,
                172, 102, 122, 12, 135, 85, 216, 218, 26, 130, 50, 219, 82, 127, 72, 124,
                135, 231, 128, 210, 237, 193, 137, 106, 235, 107, 27, 239, 11, 199, 195,
                141, 157, 242, 19, 91, 99, 62, 171, 139, 251, 23, 119, 232, 47, 173, 58,
                143,
            ];
            let result = sheyth::env::sr25519_verify(&signature, &message, &public_key);
            assert_eq!(
                result,
                Err(sheyth::env::ReturnErrorCode::Sr25519VerifyFailed.into())
            );
        }

        #[sheyth::test]
        fn test_sr25519_verify_invalid_signature() {
            // "<Bytes>hello<Bytes>" as bytes
            let message: [u8; 49] = [
                60, 66, 121, 116, 101, 115, 62, 48, 120, 52, 54, 102, 98, 55, 52, 48, 56,
                100, 52, 102, 50, 56, 53, 50, 50, 56, 102, 52, 97, 102, 53, 49, 54, 101,
                97, 50, 53, 56, 53, 49, 98, 60, 47, 66, 121, 116, 101, 115, 62,
            ];
            // alice
            let public_key: [u8; 32] = [
                212, 53, 147, 199, 21, 253, 211, 28, 97, 20, 26, 189, 4, 169, 159, 214,
                130, 44, 133, 88, 133, 76, 205, 227, 154, 86, 132, 231, 165, 109, 162,
                125,
            ];
            // alice's signature of the message - off by 1 at start
            let signature: [u8; 64] = [
                11, 125, 162, 182, 49, 112, 76, 220, 254, 147, 199, 64, 228, 18, 23, 185,
                172, 102, 122, 12, 135, 85, 216, 218, 26, 130, 50, 219, 82, 127, 72, 124,
                135, 231, 128, 210, 237, 193, 137, 106, 235, 107, 27, 239, 11, 199, 195,
                141, 157, 242, 19, 91, 99, 62, 171, 139, 251, 23, 119, 232, 47, 173, 58,
                143,
            ];
            let result = sheyth::env::sr25519_verify(&signature, &message, &public_key);
            assert_eq!(
                result,
                Err(sheyth::env::ReturnErrorCode::Sr25519VerifyFailed.into())
            );
        }
    }
}
