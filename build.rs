// Copyright (c) Qualcomm Technologies, Inc. and/or its subsidiaries.
// SPDX-License-Identifier: BSD-3-Clause
use std::process::Command;

fn main() {
    // Printing any rerun-if directive disables Cargo's default of rerunning
    // the build script when any file in the package changes, so list the
    // sources explicitly to keep the git version (and -dirty) up to date.
    println!("cargo:rerun-if-env-changed=BUILD_VERSION");
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=Cargo.toml");
    println!("cargo:rerun-if-changed=src");

    // Allow the version to be provided by the build environment, for builds
    // from a source tarball that have neither a git checkout nor git.
    let version = std::env::var("BUILD_VERSION")
        .ok()
        .filter(|v| !v.is_empty())
        .or_else(|| {
            let output = Command::new("git")
                .args(["describe", "--tags", "--dirty", "--always"])
                .output()
                .ok()?;
            String::from_utf8(output.stdout).ok()
        })
        .map(|v| v.trim().to_string())
        .filter(|v| !v.is_empty())
        .unwrap_or_else(|| "unknown".to_string());

    println!("cargo:rustc-env=BUILD_VERSION={}", version);
}
