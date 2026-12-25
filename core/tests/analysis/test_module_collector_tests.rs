// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::traits::support::case_folding_path_keys::CaseFoldingPathKeys;
use crate::traits::support::verbatim_path_keys::VerbatimPathKeys;
use crap4rust::analysis::test_module_collector::TestModuleCollector;
use crap4rust::traits::source_path::SourcePath;
use std::collections::BTreeSet;
use syn::File;
use syn::parse_file;

fn keys(texts: &[&str]) -> BTreeSet<String> {
    texts.iter().map(|text| String::from(*text)).collect()
}

fn parsed(source: &str) -> File {
    parse_file(source).expect("parse source")
}

fn path(text: &str) -> SourcePath {
    SourcePath::new(String::from(text))
}

#[test]
fn collect_case_folding_path_keys_returns_folded_key() {
    // Arrange
    let listed = vec![path("/crate/lib.rs"), path("/Crate/Tests.rs")];
    let collector = TestModuleCollector::new(&listed, &CaseFoldingPathKeys);
    let syntax = parsed("#[cfg(test)] mod tests;");

    // Act
    let result = collector.collect(&path("/crate/lib.rs"), &syntax);

    // Assert
    assert_eq!(result, keys(&["/crate/tests.rs"]));
}

#[test]
fn collect_directory_mod_rs_module_returns_its_key() {
    // Arrange
    let listed = vec![path("/crate/lib.rs"), path("/crate/tests/mod.rs")];
    let collector = TestModuleCollector::new(&listed, &VerbatimPathKeys);
    let syntax = parsed("#[cfg(test)] mod tests;");

    // Act
    let result = collector.collect(&path("/crate/lib.rs"), &syntax);

    // Assert
    assert_eq!(result, keys(&["/crate/tests/mod.rs"]));
}

#[test]
fn collect_inline_nested_test_module_returns_key_under_outer_dir() {
    // Arrange
    let listed = vec![path("/crate/lib.rs"), path("/crate/outer/tests.rs")];
    let collector = TestModuleCollector::new(&listed, &VerbatimPathKeys);
    let syntax = parsed("mod outer { #[cfg(test)] mod tests; }");

    // Act
    let result = collector.collect(&path("/crate/lib.rs"), &syntax);

    // Assert
    assert_eq!(result, keys(&["/crate/outer/tests.rs"]));
}

#[test]
fn collect_named_declaring_file_returns_key_under_its_stem() {
    // Arrange
    let listed = vec![path("/crate/walker.rs"), path("/crate/walker/tests.rs")];
    let collector = TestModuleCollector::new(&listed, &VerbatimPathKeys);
    let syntax = parsed("#[cfg(test)] mod tests;");

    // Act
    let result = collector.collect(&path("/crate/walker.rs"), &syntax);

    // Assert
    assert_eq!(result, keys(&["/crate/walker/tests.rs"]));
}

#[test]
fn collect_non_test_file_module_returns_empty() {
    // Arrange
    let listed = vec![path("/crate/lib.rs"), path("/crate/helpers.rs")];
    let collector = TestModuleCollector::new(&listed, &VerbatimPathKeys);
    let syntax = parsed("mod helpers;");

    // Act
    let result = collector.collect(&path("/crate/lib.rs"), &syntax);

    // Assert
    assert_eq!(result, BTreeSet::new());
}

#[test]
fn collect_sibling_file_module_returns_its_key() {
    // Arrange
    let listed = vec![path("/crate/lib.rs"), path("/crate/tests.rs")];
    let collector = TestModuleCollector::new(&listed, &VerbatimPathKeys);
    let syntax = parsed("#[cfg(test)] mod tests;");

    // Act
    let result = collector.collect(&path("/crate/lib.rs"), &syntax);

    // Assert
    assert_eq!(result, keys(&["/crate/tests.rs"]));
}

#[test]
fn collect_unlisted_test_module_returns_empty() {
    // Arrange
    let listed = vec![path("/crate/lib.rs"), path("/crate/unrelated.rs")];
    let collector = TestModuleCollector::new(&listed, &VerbatimPathKeys);
    let syntax = parsed("#[cfg(test)] mod tests;");

    // Act
    let result = collector.collect(&path("/crate/lib.rs"), &syntax);

    // Assert
    assert_eq!(result, BTreeSet::new());
}
