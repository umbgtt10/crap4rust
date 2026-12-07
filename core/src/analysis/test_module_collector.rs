// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use alloc::collections::BTreeSet;
use alloc::format;
use alloc::string::{String, ToString};

use syn::{File, Item, ItemMod};

use crate::analysis::impl_collector::ImplCollector;
use crate::analysis::source_path::SourcePath;
use crate::traits::path_keys::PathKeys;

// The path keys of the listed files a file's `#[cfg(test)] mod name;`
// declarations bring in. A module file is the one rustc would load --
// `name.rs` beside the declaring file, else `name/mod.rs` -- if the source
// tree lists it; files are compared by their path keys.
pub struct TestModuleCollector<'a> {
    path_keys: &'a dyn PathKeys,
    listed_keys: BTreeSet<String>,
}

impl<'a> TestModuleCollector<'a> {
    #[must_use]
    pub fn new(listed_files: &[SourcePath], path_keys: &'a dyn PathKeys) -> Self {
        let listed_keys = listed_files
            .iter()
            .map(|file| path_keys.key_of(file))
            .collect();
        Self {
            path_keys,
            listed_keys,
        }
    }

    #[must_use]
    pub fn collect(&self, file_path: &SourcePath, syntax: &File) -> BTreeSet<String> {
        self.collect_excluded_mods(&syntax.items, &Self::own_base_dir(file_path))
    }

    fn collect_excluded_mods(&self, items: &[Item], base_dir: &SourcePath) -> BTreeSet<String> {
        let mut excluded_files = BTreeSet::new();
        for item in items {
            let Item::Mod(item_mod) = item else {
                continue;
            };
            match &item_mod.content {
                Some((_, nested_items)) => {
                    let nested_dir = base_dir.join(&item_mod.ident.to_string());
                    excluded_files.extend(self.collect_excluded_mods(nested_items, &nested_dir));
                }
                None => excluded_files.extend(self.register_if_test_gated(item_mod, base_dir)),
            }
        }
        excluded_files
    }

    fn own_base_dir(file_path: &SourcePath) -> SourcePath {
        let parent = file_path
            .parent()
            .unwrap_or_else(|| SourcePath::new(String::new()));
        let stem = file_path.file_stem().unwrap_or_default();
        if matches!(stem, "lib" | "main" | "mod") {
            parent
        } else {
            parent.join(stem)
        }
    }

    fn register_if_test_gated(&self, item_mod: &ItemMod, base_dir: &SourcePath) -> Option<String> {
        if !ImplCollector::is_test_attrs(&item_mod.attrs) {
            return None;
        }
        self.resolve_file_module(base_dir, item_mod)
    }

    fn resolve_file_module(&self, base_dir: &SourcePath, item_mod: &ItemMod) -> Option<String> {
        let name = item_mod.ident.to_string();

        let sibling_file = self.path_keys.key_of(&base_dir.join(&format!("{name}.rs")));
        if self.listed_keys.contains(&sibling_file) {
            return Some(sibling_file);
        }

        let directory_file = self.path_keys.key_of(&base_dir.join(&name).join("mod.rs"));
        if self.listed_keys.contains(&directory_file) {
            return Some(directory_file);
        }

        None
    }
}
