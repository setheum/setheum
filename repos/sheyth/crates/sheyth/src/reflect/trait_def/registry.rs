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

use core::marker::PhantomData;
use sheyth_env::ContractEnv;

/// Type that is guaranteed by sheyth! to implement all sheyth! trait definitions.
///
/// This guarantee is used by sheyth! itself and can be used by sheyth! smart contract
/// authors to query static information about known sheyth! trait definitions.
///
/// # Codegen
///
/// - The `#[sheyth::trait_definition]` procedural macro generates an associated type called
///   `__sheyth_TraitInfo` for each sheyth! trait definition.
/// - Furthermore the sheyth! codegen implements the sheyth! trait definition for the
///   `TraitDefinitionRegistry` with stub implementations for all methods that guarantee
///   that they are never called.
/// - For every implemented sheyth! trait definition an sheyth! trait info object type is
///   generated that is linked to the global `TraitDefinitionRegistry` through the
///   aforementioned `__sheyth_TraitInfo` associated type.
/// - This trait info object type itself implements various traits each providing useful
///   static reflection information to the rest of the codegen about the sheyth! trait
///   definition.
///
/// # Usage
///
/// ```
/// # use sheyth::reflect::TraitDefinitionRegistry;
/// use sheyth_env::DefaultEnvironment;
///
/// #[sheyth::trait_definition]
/// pub trait TraitDefinition {
///     #[sheyth(message)]
///     fn message(&self);
/// }
///
/// /// Access the generated sheyth! trait info object type like this:
/// type TraitInfo =
///     <TraitDefinitionRegistry<DefaultEnvironment> as TraitDefinition>::__sheyth_TraitInfo;
/// ```
pub struct TraitDefinitionRegistry<E> {
    marker: PhantomData<fn() -> E>,
}

impl<E> ContractEnv for TraitDefinitionRegistry<E>
where
    E: sheyth_env::Environment,
{
    type Env = E;
}
