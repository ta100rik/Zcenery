//! Whether this program came from the Microsoft Store: packed as an MSIX (docs/studio.md).
//!
//! The Store then updates the program, and Windows deletes what it wrote in `%APPDATA%`
//! when it is uninstalled, so updates and the data folder work differently.

use std::path::Path;

/// Every MSIX has this file next to the program.
const MANIFEST: &str = "AppxManifest.xml";

/// Whether this program runs from an MSIX.
#[must_use]
pub fn is_msix() -> bool {
    std::env::current_exe().is_ok_and(|program| has_manifest(&program))
}

fn has_manifest(program: &Path) -> bool {
    program.with_file_name(MANIFEST).is_file()
}

#[cfg(test)]
#[path = "../tests/app_package.rs"]
mod tests;
