// This file is part of Setheum.
//
// Copyright (C) 2019-Present Afsall Labs.
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Dumps the runtime metadata to a SCALE-encoded file for `subxt codegen`.

fn main() {
    let out = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "metadata.scale".to_string());
    let mut ext = sp_io::TestExternalities::default();
    let bytes: Vec<u8> =
        ext.execute_with(|| setheum_runtime::Runtime::metadata_at_version(15).expect("v15 metadata").to_vec());
    std::fs::write(&out, bytes).expect("failed to write metadata");
    println!("wrote metadata to {out}");
}
