// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use alloc::collections::BTreeSet;
use alloc::string::String;

use syn::File;

use crate::analysis::source_path::SourcePath;
use crate::analysis::test_module_collector::TestModuleCollector;
use crate::traits::path_keys::PathKeys;

// The files a `#[cfg(test)] mod name;` declaration brings in, which are test
// code however they are named; `TestModuleCollector` finds them, and files
// are compared by their path keys.
pub struct TestModuleRegistry<'a> {
    path_keys: &'a dyn PathKeys,
    excluded_files: BTreeSet<String>,
}

impl<'a> TestModuleRegistry<'a> {
    #[must_use]
    pub fn build(
        files: &[(SourcePath, File)],
        listed_files: &[SourcePath],
        path_keys: &'a dyn PathKeys,
    ) -> Self {
        let collector = TestModuleCollector::new(listed_files, path_keys);
        let excluded_files = files
            .iter()
            .flat_map(|(file_path, syntax)| collector.collect(file_path, syntax))
            .collect();
        Self {
            path_keys,
            excluded_files,
        }
    }

    #[must_use]
    pub fn is_excluded(&self, file_path: &SourcePath) -> bool {
        self.excluded_files
            .contains(&self.path_keys.key_of(file_path))
    }
}
