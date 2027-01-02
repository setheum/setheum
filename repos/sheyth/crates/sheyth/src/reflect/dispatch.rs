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

use core::fmt::Display;

/// Stores various information of the respective dispatchable sheyth! message.
///
/// # Note
///
/// This trait is implemented by sheyth! for every dispatchable sheyth! message
/// of the root sheyth! smart contract. The `ID` used in the trait reflects the
/// chosen or derived selector of the dispatchable sheyth! message.
///
/// # Usage
///
/// ```
/// # use sheyth::reflect::DispatchableMessageInfo;
/// # use sheyth::{selector_id, selector_bytes};
///
/// #[sheyth::contract]
/// pub mod contract {
///     #[sheyth(storage)]
///     pub struct Contract {}
///
///     impl Contract {
///         #[sheyth(constructor)]
///         pub fn constructor() -> Self {
///             Contract {}
///         }
///
///         #[sheyth(message)]
///         pub fn message1(&self) {}
///
///         #[sheyth(message, payable, selector = 0xC0DECAFE)]
///         pub fn message2(&mut self, input1: i32, input2: i64) -> (bool, i32) {
///             unimplemented!()
///         }
///     }
/// }
///
/// use contract::Contract;
///
/// /// Asserts that the message with the selector `ID` has the following properties.
/// ///
/// /// # Note
/// ///
/// /// The `In` and `Out` generic parameters describe the input and output types.
/// fn assert_message_info<In, Out, const ID: u32>(
///     mutates: bool,
///     payable: bool,
///     selector: [u8; 4],
///     label: &str,
/// ) where
///     Contract: DispatchableMessageInfo<{ ID }, Input = In, Output = Out>,
/// {
///     assert_eq!(
///         <Contract as DispatchableMessageInfo<{ ID }>>::MUTATES,
///         mutates
///     );
///     assert_eq!(
///         <Contract as DispatchableMessageInfo<{ ID }>>::PAYABLE,
///         payable
///     );
///     assert_eq!(
///         <Contract as DispatchableMessageInfo<{ ID }>>::SELECTOR,
///         selector,
///     );
///     assert_eq!(<Contract as DispatchableMessageInfo<{ ID }>>::LABEL, label,);
/// }
///
/// fn main() {
///     assert_message_info::<(), (), { selector_id!("message1") }>(
///         false,
///         false,
///         selector_bytes!("message1"),
///         "message1",
///     );
///     assert_message_info::<(i32, i64), (bool, i32), 0xC0DECAFE_u32>(
///         true,
///         true,
///         [0xC0, 0xDE, 0xCA, 0xFE],
///         "message2",
///     );
/// }
/// ```
pub trait DispatchableMessageInfo<const ID: u32> {
    /// Reflects the input types of the dispatchable sheyth! message.
    type Input;
    /// Reflects the output type of the dispatchable sheyth! message.
    type Output;
    /// The sheyth! storage struct type.
    type Storage;

    /// The closure that can be used to dispatch into the dispatchable sheyth! message.
    ///
    /// # Note
    ///
    /// We unify `&self` and `&mut self` sheyth! messages here and always take a `&mut self`.
    /// This is mainly done for simplification but also because we can easily convert from
    /// `&mut self` to `&self` with our current dispatch codegen architecture.
    const CALLABLE: fn(&mut Self::Storage, Self::Input) -> Self::Output;

    /// Yields `true` if the dispatchable sheyth! message mutates the sheyth! storage.
    const MUTATES: bool;
    /// Yields `true` if the dispatchable sheyth! message is payable.
    const PAYABLE: bool;
    /// The selectors of the dispatchable sheyth! message.
    const SELECTOR: [u8; 4];
    /// The label of the dispatchable sheyth! message.
    const LABEL: &'static str;
}

/// Stores various information of the respective dispatchable sheyth! constructor.
///
/// # Note
///
/// This trait is implemented by sheyth! for every dispatchable sheyth! constructor
/// of the root sheyth! smart contract. The `ID` used in the trait reflects the
/// chosen or derived selector of the dispatchable sheyth! constructor.
///
/// # Usage
///
/// ```
/// # use sheyth::reflect::DispatchableConstructorInfo;
/// # use sheyth::{selector_id, selector_bytes};
///
/// #[sheyth::contract]
/// pub mod contract {
///     #[sheyth(storage)]
///     pub struct Contract {}
///
///     impl Contract {
///         #[sheyth(constructor)]
///         pub fn constructor1() -> Self {
///             Contract {}
///         }
///
///         #[sheyth(constructor, selector = 0xC0DECAFE)]
///         pub fn constructor2(input1: i32, input2: i64) -> Self {
///             Contract {}
///         }
///
///         #[sheyth(message)]
///         pub fn message(&self) {}
///     }
/// }
///
/// use contract::Contract;
///
/// /// Asserts that the constructor with the selector `ID` has the following properties.
/// ///
/// /// # Note
/// ///
/// /// The `In` and `Out` generic parameters describe the input and output types.
/// fn assert_constructor_info<In, const ID: u32>(selector: [u8; 4], label: &str)
/// where
///     Contract: DispatchableConstructorInfo<{ ID }, Input = In>,
/// {
///     assert_eq!(
///         <Contract as DispatchableConstructorInfo<{ ID }>>::SELECTOR,
///         selector,
///     );
///     assert_eq!(
///         <Contract as DispatchableConstructorInfo<{ ID }>>::LABEL,
///         label,
///     );
/// }
///
/// fn main() {
///     assert_constructor_info::<(), { selector_id!("constructor1") }>(
///         selector_bytes!("constructor1"),
///         "constructor1",
///     );
///     assert_constructor_info::<(i32, i64), 0xC0DECAFE_u32>(
///         [0xC0, 0xDE, 0xCA, 0xFE],
///         "constructor2",
///     );
/// }
/// ```
pub trait DispatchableConstructorInfo<const ID: u32> {
    /// Reflects the input types of the dispatchable sheyth! constructor.
    type Input;
    /// The sheyth! storage struct type.
    type Storage;
    /// Reflects the output type of the dispatchable sheyth! constructor.
    type Output;
    /// The type of the error returned from the constructor.
    /// Infallible constructors will have `()` as the error type.
    type Error;

    /// True if the constructor returns a `Result`.
    const IS_RESULT: bool;

    /// The closure that can be used to dispatch into the dispatchable sheyth! constructor.
    const CALLABLE: fn(Self::Input) -> Self::Output;

    /// Yields `true` if the dispatchable sheyth! constructor is payable.
    const PAYABLE: bool;

    /// The selectors of the dispatchable sheyth! constructor.
    const SELECTOR: [u8; 4];

    /// The label of the dispatchable sheyth! constructor.
    const LABEL: &'static str;
}

mod private {
    /// Seals the implementation of `ConstructorReturnType`.
    pub trait Sealed {}
}

/// Guards against using invalid contract initializer types.
///
/// # Note
///
/// Currently the only allowed types are `()` and `Result<(), E>`
/// where `E` is some unspecified error type.
/// If the contract initializer returns `Result::Err` the utility
/// method that is used to initialize an sheyth! smart contract will
/// revert the state of the contract instantiation.
pub trait ConstructorOutput<C>: private::Sealed {
    /// Is `true` if `Self` is `Result<C, E>`.
    const IS_RESULT: bool = false;

    /// The error type of the constructor return type.
    ///
    /// # Note
    ///
    /// For infallible constructors this is `()` whereas for fallible
    /// constructors this is the actual return error type. Since we only ever
    /// return a value in case of `Result::Err` the `Result::Ok` value type
    /// does not matter.
    type Error;

    /// Converts the return value into a `Result` instance.
    ///
    /// # Note
    ///
    /// For infallible constructor returns this always yields `Ok`.
    fn as_result(&self) -> Result<&C, &Self::Error>;
}

/// Stores the actual value of the constructor return type.
///
/// # Note
///
/// Currently the only allowed types are `()` and `Result<(), E>`
/// where `E` is some unspecified error type.
/// If the contract initializer returns `Result::Err` the utility
/// method that is used to initialize an sheyth! smart contract will
/// revert the state of the contract instantiation.
pub struct ConstructorOutputValue<T>(T);

impl<T> ConstructorOutputValue<T> {
    pub fn new(val: T) -> Self {
        Self(val)
    }
}

impl<T> private::Sealed for ConstructorOutputValue<T> {}

impl<C> ConstructorOutput<C> for ConstructorOutputValue<C> {
    type Error = &'static ();

    #[inline(always)]
    fn as_result(&self) -> Result<&C, &Self::Error> {
        Ok(&self.0)
    }
}

impl<C, E> ConstructorOutput<C> for ConstructorOutputValue<Result<C, E>> {
    const IS_RESULT: bool = true;
    type Error = E;

    #[inline(always)]
    fn as_result(&self) -> Result<&C, &Self::Error> {
        self.0.as_ref()
    }
}

/// Generated type used to decode all dispatchable sheyth! messages of the sheyth! smart
/// contract.
///
/// # Note
///
/// The decoder follows the sheyth! calling ABI where all sheyth! message calls start with
/// 4 bytes dedicated to the sheyth! message selector followed by the SCALE encoded
/// parameters.
///
/// # Usage
///
/// ```
/// # use sheyth::reflect::ContractMessageDecoder;
/// # use sheyth::selector_bytes;
/// # use scale::{Encode, Decode};
///
/// #[sheyth::contract]
/// pub mod contract {
///     #[sheyth(storage)]
///     pub struct Contract {}
///
///     impl Contract {
///         #[sheyth(constructor)]
///         pub fn constructor() -> Self {
///             Self {}
///         }
///
///         #[sheyth(message)]
///         pub fn message1(&self) {}
///
///         #[sheyth(message)]
///         pub fn message2(&self, input1: bool, input2: i32) {}
///     }
/// }
///
/// use contract::Contract;
///
/// fn main() {
///     // Call to `message1` without input parameters.
///     {
///         let mut input_bytes = Vec::new();
///         input_bytes.extend(selector_bytes!("message1"));
///         assert!(
///             <<Contract as ContractMessageDecoder>::Type as Decode>::decode(
///                 &mut &input_bytes[..]
///             )
///             .is_ok()
///         );
///     }
///     // Call to `message2` with 2 parameters.
///     {
///         let mut input_bytes = Vec::new();
///         input_bytes.extend(selector_bytes!("message2"));
///         input_bytes.extend(true.encode());
///         input_bytes.extend(42i32.encode());
///         assert!(
///             <<Contract as ContractMessageDecoder>::Type as Decode>::decode(
///                 &mut &input_bytes[..]
///             )
///             .is_ok()
///         );
///     }
///     // Call with invalid sheyth! message selector.
///     {
///         let mut input_bytes = Vec::new();
///         input_bytes.extend(selector_bytes!("non_existing_message"));
///         assert!(
///             <<Contract as ContractMessageDecoder>::Type as Decode>::decode(
///                 &mut &input_bytes[..]
///             )
///             .is_err()
///         );
///     }
///     // Call with invalid sheyth! message parameters.
///     {
///         let mut input_bytes = Vec::new();
///         input_bytes.extend(selector_bytes!("message2"));
///         assert!(
///             <<Contract as ContractMessageDecoder>::Type as Decode>::decode(
///                 &mut &input_bytes[..]
///             )
///             .is_err()
///         );
///     }
/// }
/// ```
pub trait ContractMessageDecoder {
    /// The sheyth! smart contract message decoder type.
    type Type: scale::Decode + ExecuteDispatchable;
}

/// Generated type used to decode all dispatchable sheyth! constructors of the sheyth! smart
/// contract.
///
/// # Note
///
/// The decoder follows the sheyth! calling ABI where all sheyth! constructor calls start with
/// 4 bytes dedicated to the sheyth! constructor selector followed by the SCALE encoded
/// parameters.
///
/// # Usage
///
/// ```
/// # use sheyth::reflect::ContractConstructorDecoder;
/// # use sheyth::selector_bytes;
/// # use scale::{Encode, Decode};
///
/// #[sheyth::contract]
/// pub mod contract {
///     #[sheyth(storage)]
///     pub struct Contract {}
///
///     impl Contract {
///         #[sheyth(constructor)]
///         pub fn constructor1() -> Self {
///             Self {}
///         }
///
///         #[sheyth(constructor)]
///         pub fn constructor2(input1: bool, input2: i32) -> Self {
///             Self {}
///         }
///
///         #[sheyth(message)]
///         pub fn message(&self) {}
///     }
/// }
///
/// use contract::Contract;
///
/// fn main() {
///     // Call to `constructor1` without input parameters.
///     {
///         let mut input_bytes = Vec::new();
///         input_bytes.extend(selector_bytes!("constructor1"));
///         assert!(
///             <<Contract as ContractConstructorDecoder>::Type as Decode>::decode(
///                 &mut &input_bytes[..]
///             )
///             .is_ok()
///         );
///     }
///     // Call to `constructor2` with 2 parameters.
///     {
///         let mut input_bytes = Vec::new();
///         input_bytes.extend(selector_bytes!("constructor2"));
///         input_bytes.extend(true.encode());
///         input_bytes.extend(42i32.encode());
///         assert!(
///             <<Contract as ContractConstructorDecoder>::Type as Decode>::decode(
///                 &mut &input_bytes[..]
///             )
///             .is_ok()
///         );
///     }
///     // Call with invalid sheyth! constructor selector.
///     {
///         let mut input_bytes = Vec::new();
///         input_bytes.extend(selector_bytes!("non_existing_constructor"));
///         assert!(
///             <<Contract as ContractConstructorDecoder>::Type as Decode>::decode(
///                 &mut &input_bytes[..]
///             )
///             .is_err()
///         );
///     }
///     // Call with invalid sheyth! constructor parameters.
///     {
///         let mut input_bytes = Vec::new();
///         input_bytes.extend(selector_bytes!("constructor2"));
///         assert!(
///             <<Contract as ContractConstructorDecoder>::Type as Decode>::decode(
///                 &mut &input_bytes[..]
///             )
///             .is_err()
///         );
///     }
/// }
/// ```
pub trait ContractConstructorDecoder {
    /// The sheyth! smart contract constructor decoder type.
    type Type: DecodeDispatch + ExecuteDispatchable;
}

/// Starts the execution of the respective sheyth! message or constructor call.
///
/// # Note
///
/// Implemented by the sheyth! smart contract message or constructor decoder.
pub trait ExecuteDispatchable {
    /// Executes the sheyth! smart contract message or constructor.
    fn execute_dispatchable(self) -> Result<(), DispatchError>;
}

/// An error that can occur during dispatch of sheyth! dispatchables.
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum DispatchError {
    /// Failed to decode into a valid dispatch selector.
    InvalidSelector,
    /// The decoded selector is not known to the dispatch decoder.
    UnknownSelector,
    /// Failed to decode the parameters for the selected dispatchable.
    InvalidParameters,
    /// Failed to read execution input for the dispatchable.
    CouldNotReadInput,
    /// Invalidly paid an unpayable dispatchable.
    PaidUnpayableMessage,
}

impl Display for DispatchError {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

impl DispatchError {
    /// Returns a string representation of the error.
    #[inline]
    fn as_str(&self) -> &'static str {
        match self {
            Self::InvalidSelector => "unable to decode selector",
            Self::UnknownSelector => "encountered unknown selector",
            Self::InvalidParameters => "unable to decode input",
            Self::CouldNotReadInput => "could not read input",
            Self::PaidUnpayableMessage => "paid an unpayable message",
        }
    }
}

impl From<DispatchError> for scale::Error {
    #[inline]
    fn from(error: DispatchError) -> Self {
        Self::from(error.as_str())
    }
}

/// Decodes an sheyth! dispatch input into a known selector and its expected parameters.
///
/// # Note
///
/// This trait is automatically implemented for sheyth! message and constructor decoders.
///
/// # Errors
///
/// Returns an error if any of the decode steps failed:
///
/// - `InvalidSelector`: The first four bytes could not properly decoded into the
///   selector.
/// - `UnknownSelector`: The decoded selector did not match any of the expected ones.
/// - `InvalidParameters`: Failed to decoded the parameters for the selected dispatchable.
///
/// The other dispatch errors are handled by other structures usually.
///
/// # Usage
///
/// ```
/// # use sheyth::reflect::{ContractMessageDecoder, DecodeDispatch, DispatchError};
/// # use sheyth::selector_bytes;
/// # use scale::Encode;
///
/// #[sheyth::contract]
/// pub mod contract {
///     #[sheyth(storage)]
///     pub struct Contract {}
///
///     impl Contract {
///         #[sheyth(constructor)]
///         pub fn constructor() -> Self { Self {} }
///
///         #[sheyth(message)]
///         pub fn message(&self, input_1: bool, input_2: i32) {}
///     }
/// }
///
/// use contract::Contract;
///
/// fn main() {
///     // Valid call to `message`:
///     {
///         let mut input_bytes = Vec::new();
///         input_bytes.extend(selector_bytes!("message"));
///         input_bytes.extend(true.encode());
///         input_bytes.extend(42i32.encode());
///         assert!(
///             <<Contract as ContractMessageDecoder>::Type as DecodeDispatch>::decode_dispatch(
///                 &mut &input_bytes[..]).is_ok()
///         );
///     }
///     // Invalid call with invalid selector (or empty input).
///     {
///         let mut input_bytes = Vec::new();
///         assert_eq!(
///             <<Contract as ContractMessageDecoder>::Type
///                 as DecodeDispatch>::decode_dispatch(&mut &input_bytes[..])
///                 # .map(|_| ())
///                 .unwrap_err(),
///             DispatchError::InvalidSelector,
///         );
///     }
///     // Invalid call to `message` with unknown selector.
///     {
///         let mut input_bytes = Vec::new();
///         input_bytes.extend(selector_bytes!("unknown_selector"));
///         assert_eq!(
///             <<Contract as ContractMessageDecoder>::Type
///                 as DecodeDispatch>::decode_dispatch(&mut &input_bytes[..])
///                 # .map(|_| ())
///                 .unwrap_err(),
///             DispatchError::UnknownSelector,
///         );
///     }
///     // Invalid call to `message` with invalid (or missing) parameters.
///     {
///         let mut input_bytes = Vec::new();
///         input_bytes.extend(selector_bytes!("message"));
///         assert_eq!(
///             <<Contract as ContractMessageDecoder>::Type
///                 as DecodeDispatch>::decode_dispatch(&mut &input_bytes[..])
///                 # .map(|_| ())
///                 .unwrap_err(),
///             DispatchError::InvalidParameters,
///         );
///     }
/// }
/// ```
pub trait DecodeDispatch: scale::Decode {
    fn decode_dispatch<I: scale::Input>(input: &mut I) -> Result<Self, DispatchError>;
}
