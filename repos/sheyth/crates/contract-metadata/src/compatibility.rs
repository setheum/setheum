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

use std::collections::HashMap;

use anyhow::{
    anyhow,
    bail,
    Result,
};
use semver::{
    Version,
    VersionReq,
};

/// Version of the currently executing `cargo-contract` binary.
const VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Debug, serde::Deserialize)]
struct Compatibility {
    #[serde(rename = "cargo-contract")]
    cargo_contract_compatibility: HashMap<Version, Requirements>,
}

#[derive(Debug, serde::Deserialize)]
struct Requirements {
    #[serde(rename = "sheyth")]
    sheyth_requirements: Vec<VersionReq>,
}

/// Checks whether the contract's sheyth! version is compatible with the cargo-contract
/// binary.
pub fn check_contract_sheyth_compatibility(
    sheyth_version: &Version,
    cargo_contract_version: Option<Version>,
) -> Result<()> {
    let compatibility_list = include_str!("../compatibility_list.json");
    let compatibility: Compatibility = serde_json::from_str(compatibility_list)?;
    let cargo_contract_version = if let Some(version) = cargo_contract_version {
        version
    } else {
        semver::Version::parse(VERSION).expect("Parsing version failed")
    };
    let sheyth_req = &compatibility
        .cargo_contract_compatibility
        .get(&cargo_contract_version)
        .ok_or(anyhow!(
            "Missing compatibility configuration for cargo-contract: {}",
            cargo_contract_version
        ))?
        .sheyth_requirements;

    // Sheyth! requirements can not be empty
    if sheyth_req.is_empty() {
        bail!(
            "Missing sheyth! requirements for cargo-contract: {}",
            cargo_contract_version
        );
    }

    // Check if the sheyth! version matches any of the requirement
    if !sheyth_req.iter().any(|req| req.matches(sheyth_version)) {
        // Get required sheyth! versions
        let sheyth_required_versions = sheyth_req
            .iter()
            .map(|req| format!("'{}'", req))
            .collect::<Vec<_>>()
            .join(", ");

        let sheyth_update_message = format!(
            "change the sheyth! version of your contract to {}",
            sheyth_required_versions
        );
        let contract_not_compatible_message = "This version of cargo-contract is not \
                                                    compatible with the contract's sheyth! version.";

        // Find best cargo-contract version
        let best_cargo_contract_version = compatibility
            .cargo_contract_compatibility
            .iter()
            .filter_map(|(ver, reqs)| {
                if reqs
                    .sheyth_requirements
                    .iter()
                    .any(|req| req.matches(sheyth_version))
                {
                    return Some(ver)
                }
                None
            })
            .max_by(|&a, &b| {
                match (!a.pre.is_empty(), !b.pre.is_empty()) {
                    (false, true) => std::cmp::Ordering::Greater,
                    (true, false) => std::cmp::Ordering::Less,
                    (_, _) => a.cmp(b),
                }
            })
            .ok_or(anyhow!(
                "{} {}",
                contract_not_compatible_message,
                sheyth_update_message
            ))?;

        bail!(
            "{} Please use cargo-contract in version \
            '{}' or {}",
            contract_not_compatible_message,
            best_cargo_contract_version,
            sheyth_update_message
        );
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;

    #[test]
    fn sheyth_check_failes_when_incompatible_version() {
        let sheyth_version = Version::new(3, 2, 0);
        let cargo_contract_version = Some(Version::new(3, 2, 0));
        let res = check_contract_sheyth_compatibility(
            &sheyth_version,
            cargo_contract_version.clone(),
        )
        .expect_err("Sheyth version check should fail");

        assert_eq!(
            res.to_string(),
            "This version of cargo-contract is not compatible with the contract's sheyth! version. \
            Please use cargo-contract in version '1.5.0' or change \
            the sheyth! version of your contract to '^4.0.0-alpha.3', '^4.0.0'"
        );

        let sheyth_version =
            Version::parse("4.0.0-alpha.1").expect("Parsing version must work");
        let res = check_contract_sheyth_compatibility(&sheyth_version, cargo_contract_version)
            .expect_err("Sheyth version check should fail");

        assert_eq!(
            res.to_string(),
            "This version of cargo-contract is not compatible with the contract's sheyth! version. \
            Please use cargo-contract in version '1.5.0' or change \
            the sheyth! version of your contract to '^4.0.0-alpha.3', '^4.0.0'"
        );
    }

    #[test]
    fn sheyth_check_succeeds_when_compatible_version() {
        let sheyth_version = Version::new(4, 2, 0);
        let cargo_contract_version = Some(Version::new(3, 2, 0));
        let res = check_contract_sheyth_compatibility(&sheyth_version, cargo_contract_version);
        assert!(res.is_ok());

        let sheyth_version =
            Version::parse("5.0.0-rc.3").expect("Parsing version must work");
        let res = check_contract_sheyth_compatibility(&sheyth_version, None);
        assert!(res.is_ok());
    }

    #[test]
    fn check_current_sheyth_and_cargo_contract_versions() {
        // Current `cargo-contract` version is 5.0.3
        let cargo_contract_version = Some(Version::new(5, 0, 3));

        let sheyth_version = Version::new(5, 1, 1);
        let res = check_contract_sheyth_compatibility(
            &sheyth_version,
            cargo_contract_version.clone(),
        );
        assert!(res.is_ok());

        let sheyth_version = Version::new(5, 0, 0);
        let res = check_contract_sheyth_compatibility(
            &sheyth_version,
            cargo_contract_version.clone(),
        );
        assert!(res.is_ok());

        let sheyth_version = Version::new(5, 1, 0);
        let res = check_contract_sheyth_compatibility(&sheyth_version, cargo_contract_version);
        assert!(res.is_ok());
    }
}
