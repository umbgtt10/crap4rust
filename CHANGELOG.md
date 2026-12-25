# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Changed

- Stage 2 runs on serge4rust 0.3.7 and gates cargo-octopus4rust, right after
  cargo-shear and before mudball4rust: no struct holding injected
  collaborators writes two of them on one path, or tangles them, beyond the
  tool's thresholds. No struct reaches one, so there is no baseline file. CI
  installs cargo-octopus4rust.
- Stage 2 runs on serge4rust 0.3.6 and gates cargo-mudball4rust, right after
  cargo-shear and before dry4rust: every import between a crate's files and
  every dependency between the workspace's crates follows the folder tree as
  one DAG, against `mudball4rust-baseline.json`, which holds no offence, only
  the figures. CI installs cargo-mudball4rust.
- The library's modules follow its folders as one DAG, as cargo-mudball4rust
  asks: the records each port speaks sit in `traits/` beside it, each of the
  five seams `App` runs on sits beside its implementation, and `App` sits
  above them all at the crate's root. Breaking for a dependent of
  `crap4rust-core`; nothing else changes. Module paths, old -> new:
  - `analysis::source_path` -> `traits::source_path`
  - `analysis::source_read_failure` -> `traits::source_read_failure`
  - `coverage_io::coverage_failure` -> `traits::coverage_failure`
  - `coverage_io::export` -> `traits::export`
  - `coverage_io::export_chunk` -> `traits::export_chunk`
  - `coverage_io::export_function` -> `traits::export_function`
  - `invocation::package_context` -> `traits::package_context`
  - `invocation::package_description` -> `traits::package_description`
  - `invocation::target_description` -> `traits::target_description`
  - `invocation::workspace_description` -> `traits::workspace_description`
  - `invocation::workspace_read_failure` -> `traits::workspace_read_failure`
  - `traits::coverage_provider` -> `coverage_io::coverage_provider`
  - `traits::function_discovery` -> `analysis::function_discovery`
  - `traits::package_resolver` -> `invocation::package_resolver`
  - `traits::reporter` -> `reporting::reporter`
  - `traits::scorer` -> `reporting::scorer`
  - `invocation::app` -> `app`
- `cargo-crap4rust`'s library: `invocation::cargo_config` ->
  `system::cargo_config`, beside the cargo adapters that read it.

## [0.12.0] - 2026-12-07

The path keys enter through a constructor, as stern4rust 0.27.0's
`constructor-injection` asks: `crap4rust-core` gains `TestModuleCollector`,
and nothing it had changes. What the tool reports does not move.

### Changed

- The resolution of `#[cfg(test)] mod name;` declarations moves out of
  `TestModuleRegistry` into `TestModuleCollector`, a new public type of
  `crap4rust-core` built once with the listed files and the `PathKeys`, so
  no function takes the `PathKeys` on each call -- stern4rust 0.27.0's
  `constructor-injection`. The library gains the type;
  `TestModuleRegistry::build` and `is_excluded` are unchanged, and what the
  tool reports does not move.

### Removed

- `just sync` and `cargo xtask sync`: stage 1 no longer starts with
  `cargo update`. `just ripe` plans each compatible move and the round applies
  it under both stages; a blind sync inside them moved more than the upgrade
  being checked.

## [0.11.0] - 2026-11-28

Breaking for the library: `crap4rust-core` reads Rust with syn 3 where it
read syn 2, and the syn types its API takes and returns are syn 3's, so a
dependent handing it syn 2's moves to syn 3 with it. The scores do not move:
a `match` guard is scored from the arm's pattern, where syn 3 holds it, and
over this repository and three others, 1,378 functions in all, the human and
JSON reports are byte for byte those of the syn 2 build. The command line,
the report formats and the exit codes are unchanged. The rest of the release
is how the repository gates itself: every gate from serge4rust, both stages
declared to ripe4rust, and validation tests that find the built binary
wherever cargo puts it.

### Changed

- `crap4rust-core` depends on syn 3 (3.0.10) where it depended on syn 2, so
  the syntax tree it reads is syn 3's. What the tool reports does not move:
  over this repository and three others, 1,378 functions in all, its human
  and JSON reports are byte for byte those of the syn 2 build. A `match`
  guard is read from the arm's pattern, a `Pat::Guard` in syn 3, where syn 2
  held it in a field of the arm. The library's API moves with it:
  `cognitive_complexity` takes syn 3's `Block`, `ImplCollector` its
  `ItemImpl` and `Attribute`, `ItemVisitor::visit_items` and
  `TestModuleRegistry::build` its `File`, and `DiscoveryFailure::Parse`
  holds its `Error`, so a dependent handing them syn 2's types moves to syn 3
  with it.
- The gates come from serge4rust 0.3.3, the house's gates as a library,
  declared in `[workspace.dependencies]`: every gate, the stage that runs them
  in order, the command runner, crap4rust's JSON report and the commit
  scoring. `xtask` keeps `src/main.rs` alone, configuring them with this
  repository's constants, and its own copies and their tests are gone. Every
  argument, streamed line and verdict of both stages is unchanged, but for how
  a few failures read: a tool ending with an exit code it does not document
  "could not run, exit code 2", one ended by a signal "could not run,
  terminated by signal", a report that cannot be read with the run's
  "(exit code 101)", and a single crappy function "1 crappy function
  detected".
- The validation tests find the built `cargo-crap4rust` through
  `validation::binary::Binary`: under the profile's directory in the target
  directory `cargo metadata` names, asked once per test process, failing with
  the build to run when it is not there. assert_cmd's `Command::cargo_bin`,
  which they used, looks beside the test executable for a binary of another
  package, and cargo 1.100 runs test executables from elsewhere;
  `CARGO_TARGET_TMPDIR`, read for a while instead, is in the build directory,
  which `build.build-dir` can move away from the target directory.

### Added

- The root `Cargo.toml` declares both stages as the gates an upgrade must
  pass, `[workspace.metadata.ripe4rust] gates = ["just stage1", "just
  stage2"]`, and `just ripe` prints `cargo ripe4rust plan`'s plan, applying
  nothing. `published = ["crap4rust-core"]` beside them names the crate others
  depend on as a library.

### Removed

- `.dry4rust-ignore.toml`. Its two fingerprints held plain constructors --
  `Self { a, b, c, d }` -- out of the duplication gate until dry4rust left
  them out itself; under dry4rust 0.5.0 both matched nothing, and
  `cargo dry4rust cleanup` removed them as stale.

## [0.10.0] - 2026-11-25

Scores change. A mutation-testing round -- sentinel4rust's survivors on
f6f0ab7, answered -- reported five defects, and four of them change what is
scored or how: a module named `build`, an `impl` in a function body, a
decision point inside a condition, a guard, a cast or a `const` block, and
duplicate coverage records. The command line, the report formats and the
exit codes are unchanged. `crap4rust-core`'s API changes in two records --
`PackageContext` gains a field, `WorkspaceDescription` loses one -- hence a
minor release.

### Fixed

- A file named `build.rs` is scored unless it is the package's build script.
  Every `build.rs` at any depth was left out, so a `src/build.rs` that
  `mod build;` declares was never scored. The build script is the
  `custom-build` target cargo metadata lists, compared by path key, so one
  at a custom path (`build = "tools/gen.rs"`) under a source root is left out
  too.
- An `impl` written directly in a function body is scored, as one inside a
  `mod` there always was: its methods' decision points count toward the
  enclosing function, where they counted 0.
- `if` and `while` conditions -- `if let` and `while let` included -- and
  `match` guards are walked like any other expression, so a decision point
  inside one is scored: the `match` an `if let` binds from, an `if` in a
  call's argument. Only `&&` and `||` were counted there. A condition is
  scored at its `if`'s or `while`'s nesting, a guard at its arm's; each `&&`
  and `||` still counts once.
- A cast's operand, a `const { .. }` block's body and a `&raw` borrow's place
  are walked; they scored 0 whatever they held.
- Duplicate coverage records for one `(file, line)` resolve to the record
  with the most covered regions -- of two with as many, the one with fewer
  regions -- in either arrival order; they are never summed. Summing was not
  monotone: `3/5` beside a `0/5` ghost kept 0.6, beside a `1/5` duplicate it
  fell to 0.4. Two non-zero duplicates no longer add up (`3/5` and `2/5` keep
  `3/5`, not `5/10`), nor two zero ones (`0/3` and `0/2` keep `0/2`, not
  `0/5`). `ADR-SymmetricDuplicateCoverageHandling` carries the amendment.

### Changed

- `invocation::package_context::PackageContext` gains `build_script:
  Option<SourcePath>`, the `custom-build` target's source path, which
  `CargoPackageResolver` fills. A `PackageContext` literal names it.
- `invocation::workspace_description::WorkspaceDescription` loses
  `root_package`: nothing read it. `CargoWorkspaceReader` no longer fills it.
- `CargoPackageResolver` no longer picks the root package of a workspace of
  one ahead of its members: under `cargo metadata --no-deps` they are the same
  package, so the packages a run covers are unchanged.
- Restated without their redundancy, with no change in behaviour: the
  complexity walker's `Expr::Macro` arm, `ItemVisitor::visit_item`'s `Enum |
  Struct` arm and a test in `ImplCollector::is_test_path` that its other
  test implied. `logical_expr_score`, which scored conditions and guards, is
  gone: the general walker scores them.

### Added

- Stage 2 ends with `cargo deny`: advisories, licences, bans and sources
  against `deny.toml`, the advisory database fetched first and the check run
  `--frozen`.
- Stage 1 starts with `just sync`: `cargo update`, in the lock file only.
  anyhow is at 1.0.104 there, past RUSTSEC-2026-0190.
- Every commit message carries `core`'s grip and braintax, scored as staged
  by the commit-msg hook in `.githooks/` (`cargo xtask grip-braintax`),
  enabled once a clone by `just hooks`.
- The mutation round's tests, each seen failing against its mutant: 46 for
  the complexity walker, nine for file selection, test attributes, receivers
  and path equality, six for coverage, configuration and verdict boundaries;
  and the tests of each fix above.
- `docs/OPEN_POINTS.md` records two items left open: retiring
  `FileWalker::is_selected_relative_file`, the raw-path check the keyed one
  repeats, and one shared "is this test code?" check for crap4rust and its
  sibling tools -- `#[cfg(not(test))]` and `#[cfg_attr(test, ..)]` items are
  still taken for test code and left unscored.

### Removed

- Five tests of records alone, in four files, each restating a derived
  `Clone` or `PartialEq`; the records' fields stay checked where they are
  produced.

## [0.9.0] - 2026-10-27

The tool's behaviour and command line are unchanged -- its stdout, stderr and
exit codes are compared byte for byte against 0.8.2 -- with one exception: a
`.rs` file whose path is not UTF-8 now fails the run, naming the file, where
0.8.2 scored it under a lossy name. Such a file cannot be a `mod` (identifiers
are UTF-8), only a `#[path]` target. The repository splits
into a technology-free core and a cli crate
(`docs/history/[IMPLEMENTED] CORE_CLI_SPLIT.md`), which changes how the library
is packaged and much of its API.

### Changed (packages)
- `cargo-crap4rust` is now the command-line crate (`cli/`): the
  `cargo-crap4rust` binary and a library, `crap4rust_cli`. The analysis library
  `crap4rust` is published by a new package, `crap4rust-core` (`core/`); a
  dependent replaces `cargo-crap4rust` with `crap4rust-core`, and paths under
  `crap4rust::` stay for what remains there. Both crates share the workspace's
  version.
- `invocation::args::Args` moves to `crap4rust_cli::invocation::args::Args` and
  `invocation::entry_point::EntryPoint` to
  `crap4rust_cli::invocation::entry_point::EntryPoint`, unchanged.
- `Config::from_args(Args)` is gone: `Args::config()` builds the `Config`.
- Two new ports, implemented on disk by cli: `traits::source_tree::SourceTree`
  (`rust_files`, `read_source`; `crap4rust_cli::system::walkdir_source_tree::WalkdirSourceTree`)
  and `traits::path_keys::PathKeys` (`key_of`, the key a source file and a
  coverage record are matched by; `crap4rust_cli::system::canonical_path_keys::CanonicalPathKeys`,
  which is what `analysis::normalize_path::normalize_path` was).
- Paths in the core are `analysis::source_path::SourcePath`, text with `/` as
  its only separator: `PackageContext`'s `manifest_dir`, `workspace_root` and
  `source_roots`, `FileWalker::process_source_root` and `relative_file`,
  `TestModuleRegistry::is_excluded`. A file the tree cannot read fails with
  `analysis::source_read_failure::SourceReadFailure`.
- `SourceFunctionDiscovery::new(&dyn SourceTree, &dyn PathKeys)`,
  `FileWalker::new(&PackageContext, &dyn SourceTree, &dyn PathKeys)`,
  `TestModuleRegistry::build(files, listed_files, &dyn PathKeys)` -- a
  `#[cfg(test)] mod` file is found among the files the tree listed rather than
  on disk -- and `LlvmCovProvider::new(&dyn PathKeys)`, with
  `load_coverage_records(path, &dyn PathKeys)`. `App` takes a lifetime, so its
  parts may borrow the ports.
- The workspace is read through a third port,
  `traits::workspace_reader::WorkspaceReader` (`describe`), into the core's own
  records -- `invocation::{workspace_description::WorkspaceDescription,
  package_description::PackageDescription, target_description::TargetDescription}`
  -- and fails with `invocation::workspace_read_failure::WorkspaceReadFailure`;
  `crap4rust_cli::system::cargo_workspace_reader::CargoWorkspaceReader` runs
  `cargo metadata --no-deps` for it. `CargoPackageResolver::new()` is
  `CargoPackageResolver::new(&dyn WorkspaceReader)`, and
  `SourceRootCollector` reads `TargetDescription`s where it read
  `cargo_metadata::Target`s.
- Coverage comes through a fourth port, `traits::coverage_source::CoverageSource`
  (`export`), as the core's export records, and fails with
  `coverage_io::coverage_failure::CoverageFailure`, which says what its cause
  says. `crap4rust_cli::system::llvm_cov_source::LlvmCovSource` reads the
  `--coverage` file or has `cargo llvm-cov` generate one, and parses its JSON;
  `coverage_io::llvm_cov_provider::LlvmCovProvider`, `llvm_cov_builder::LlvmCovBuilder`
  and `llvm_cov_failure::LlvmCovFailure` move to `crap4rust_cli::system`
  (`LlvmCovProvider` as `LlvmCovSource`). What `coverage_io::coverage::load_coverage_records`
  computed from the export -- regions covered of the total per function, at
  the line its first region starts -- is
  `coverage_io::export_coverage_provider::ExportCoverageProvider`, the core's
  `CoverageProvider`; `CoverageProvider::provide` no longer takes the `Config`.
  `Export`, `ExportChunk` and `ExportFunction` no longer derive `Deserialize`
  and now derive `Clone`, `Default`, `PartialEq` and `Eq`.
- `Config` loses `coverage_path`, `manifest_path`, `features`, `all_features`
  and `no_default_features`, with their getters and `with_` steps: they are
  what reaches cargo, and `Args::cargo_config()` puts them in the record
  `crap4rust_cli::invocation::cargo_config::CargoConfig`.
- The report is a string: `Reporter::render` returns the text it used to
  print, and `App::run` returns an `invocation::run_outcome::RunOutcome` --
  that text and the exit code, 0 or 1 -- where it printed and returned an
  `ExitCode`; printing it and the process exit code are
  `crap4rust_cli::invocation::entry_point::EntryPoint`'s.
  `ProjectReport::exit_code` returns that number as a `u8`.
- `reporting::stdout_reporter::StdoutReporter` is gone: the human report is
  `reporting::human_reporter::HumanReporter`, the JSON report
  `crap4rust_cli::system::json_reporter::JsonReporter`, same text, and
  `EntryPoint` picks one by `--output-format`. `reporting::output_format::OutputFormat`
  moves to `crap4rust_cli::invocation::output_format::OutputFormat`, and
  `Config` loses `output_format` and `with_output_format`.
  `FunctionReport`, `ProjectReport` and `Verdict` no longer derive `Serialize`:
  the JSON reporter keeps its own records, field for field.
- The core library is `#![no_std]` and depends on `proc-macro2` and `syn`
  only. anyhow leaves it: its functions fail with error types of their own,
  whose messages and causes are the ones anyhow printed --
  `invocation::run_failure::RunFailure` (`App::run`, `PackageResolver::resolve`,
  `CargoPackageResolver`) and `analysis::discovery_failure::DiscoveryFailure`
  (`FunctionDiscovery::discover`, `FileWalker::process_source_root`).
  `CoverageIndex` keeps its records in a `BTreeMap`, so
  `CoverageIndex::match_function_coverage` takes a `BTreeMap` where it took a
  `HashMap`.

### Changed

- `invocation::cli` is now `invocation::args`, named after the `Args` it
  holds, which stern4rust 0.16.0's new `named-subject` rule asks for: a source
  file is named after its subject. The command line, output and exit codes are
  unchanged; the test file moves with it, to `args_tests.rs`.
- `invocation::app::run_from_args` is
  `invocation::entry_point::EntryPoint::run_from_args`, and the free `run`,
  which nothing called, is gone with the `Args::parse_args` only it used:
  `main.rs` already enters through `EntryPoint`. `impl_collector`'s six helpers
  -- `qualified_name`, `is_test_attrs`, `start_line`, `end_line` and two private
  ones -- are associated functions of `ImplCollector`. Both for stern4rust
  0.17.0's `owned-functions`: a file with a subject holds no free function. All
  twenty-four stern4rust rules apply to every workspace member.
- `FileWalker::process_source_root`, `LlvmCovBuilder::add_packages` and
  `execute`, and `ProjectReport::exit_code` are `pub`, each with tests of its
  own, where they were `pub(crate)`: other files of the library call them, and
  stern4rust's coming `public-or-private` rule asks that a method be `pub` or
  private.
- `App::new(config)`, which built its own parts, is gone: `App::with_deps` is
  renamed `App::new` and is the only constructor, taking every dependency, for
  stern4rust's coming `injected-dependencies` rule -- a field declared as a
  trait holds only what the caller passed in. The concrete parts are built by
  the composition root `invocation::entry_point::EntryPoint`, in its
  `run_from_args`.
- `Config`, `Args`, `ProjectReport` and `CoverageRecord` keep their fields
  private behind getters: they have behaviour, and stern4rust's coming
  `records-and-objects` rule asks an object to hide its fields. Each field,
  `pub` in 0.8.2, is read through a getter named after it; `ProjectReport` and
  `CoverageRecord` are built by `new`, and `Config`, fourteen fields wide, by
  `Config::from_args` as before or by `Config::default()` and a `with_<field>`
  step per field. `SourceFunction`, `PackageContext`, `FunctionReport`,
  `ProjectMetrics` and the `Export` types keep the `pub` fields they had.
- `ExportChunk` and `ExportFunction` live in `coverage_io::export_chunk` and
  `coverage_io::export_function`, a file each, where 0.8.2 declared them beside
  `Export` in `coverage_io::export`: each is named in the public API, as the
  type of a `pub` field, and stern4rust's coming `record-home` rule puts such a
  record in a file named after it.

### Added
- Stage 2 gains a first gate, "Technology-free core": the core's manifest may
  name only `proc-macro2` and `syn`, in any section; its crate root must carry
  `#![no_std]` and `#![forbid(unsafe_code)]`; and no file under `core/src` or
  `core/tests` may reach `std::{env,fs,io,net,os,process}`, the printing
  macros, the file-system methods of `Path` or `extern crate std`. dry4rust
  makes one run over both published crates' sources, and crap4rust,
  twin4rust and iceberg4rust measure both.
- `.cargo/mutants.toml` scopes cargo-mutants to `core/src`, each mutant
  tested by core's own tests: 478 mutants.

- `Config`, `FunctionReport`, `Verdict` and `OutputFormat` derive `Default` --
  `Verdict::Clean`, and `OutputFormat::Human`, the command line's default -- so
  a wide `FunctionReport` literal can end in `..Default::default()` and a
  `Config` can start from `Config::default()`.

## [0.8.2] - 2026-10-10

A patch release: the tool's command line, output and exit codes are exactly
those of 0.8.1. Patch rather than minor because no `pub` item of the
`crap4rust` library changed signature -- the one source change in `core/` is
inside two private functions of `TestModuleRegistry`. What changed is how this
repository holds itself to its gates.

### Changed

- `TestModuleRegistry` returns the test-gated module files it finds instead of
  writing them through a `&mut HashSet` parameter, which stern4rust 0.14.0's
  new `returned-mutations` rule forbids in `src/`. The recursion unions the
  sets the shared one used to accumulate, so the files excluded from
  discovery are unchanged.
- Every stern4rust rule now applies to every workspace member: all twenty-two,
  with nothing skipped, selected or unconfigured. `validation` had skipped
  `paired-test-file`, because its two test files were named for source files
  in a package with no `src/`. It now has one: `Fixture` and `Source`, the
  helpers both test files already shared -- one of them in two copies --
  moved with their matching and panic messages unchanged, and each test file
  is named for the apparatus it is built on. Every validation test is kept with its assertions untouched. The
  house-rules gate scans `validation` alongside `cargo-crap4rust` and `xtask`,
  the same set a bare `cargo stern4rust` at the root scans.
- Stage 2 gains a fifth gate, `cargo dry4rust`, second after the house rules:
  no duplicated code in `core/src` beyond `dry4rust-baseline.json`, counting
  units of 25 AST nodes or more. The baseline holds the one group already
  there -- `App::with_deps` and `ImplCollector::new`, two field-by-field
  constructors that share a shape and no logic. CI installs `cargo-dry4rust`
  beside the other stage-2 tools, and the README lists it.

## [0.8.1] - 2026-10-02

### Fixed

- The crates.io page shows the README. The package lives in `core/` and the
  README at the repository root, so cargo found none to ship: every release up
  to 0.8.0 went out with `readme = false` and crates.io said "No Readme". The
  manifest now names `../README.md`, which cargo copies into the package.
- The README's links to `docs/`, `CHANGELOG.md` and `LICENSE` are absolute.
  crates.io resolves a relative link against the package's own directory,
  `core/`, where none of those files exist.

No code changes since 0.8.0.

## [0.8.0] - 2026-08-24

### Fixed

- An absent `cargo-llvm-cov` now says so. crap4rust generates coverage by
  running `cargo llvm-cov`, and when that subcommand is not installed cargo
  itself runs, writes ``no such command: `llvm-cov` `` to stderr and exits
  101. `LlvmCovBuilder` discarded that stderr and hung its "ensure
  cargo-llvm-cov is installed" hint off the spawn failure instead — which
  fires only when `cargo` itself cannot be found, and so never fired for the
  case it described. All that reached the user was

      cargo llvm-cov failed with exit code Some(101)

  naming neither the cause nor the fix. Reported as issue #1.

  stderr is now captured rather than nulled, and `LlvmCovFailure` turns the
  exit code and stderr into a message: a missing subcommand names the install
  command, and any other failure carries `cargo llvm-cov`'s own stderr
  alongside the code. stdout stays inherited, so a long coverage run still
  reports progress.

### Added

- `coverage_io::llvm_cov_failure::LlvmCovFailure`, mapping a failed coverage
  run to an explanation. A struct over data rather than a process wrapper, so
  the mapping is tested without invoking cargo.

### Changed

- The install instructions name `cargo-llvm-cov` and the `llvm-tools` rustup
  component, neither of which ships with crap4rust and neither of which is
  optional unless `--coverage` supplies a report produced elsewhere. README
  also gains a Development section listing every tool the two gate stages
  need, including that `cargo-llvm-cov` is required by stage 1 as well —
  the validation tests drive the built binary through the coverage path.
- Stage 2 gates on `cargo twin4rust` instead of `cargo grip4rust`. The grip
  gate scored this repository's own testability at 63 against a threshold of
  70, with no plan to close the gap: the distance came from `App::new()`'s
  composition-root shape rather than from a defect, and splitting it up to
  raise the number was rejected as gaming the heuristic. The mirrored-test
  gate replaces it with a property this crate can satisfy — every source file
  under `src/` has a test file beside it. `Invoke-GripGate` and its 69 lines
  of JSON scraping are gone.
- `OPEN_POINTS.md` moved to `docs/OPEN_POINTS.md`, alongside the other
  long-form documentation.

### Removed

- The `OPEN_POINTS` entry tracking the grip score against its threshold. It
  described the behaviour of a gate that no longer exists.

## [0.7.0] - 2026-07-26

### Fixed

- `CoverageIndex::from_records` discards a zero-coverage duplicate record in
  favor of a non-zero one for the same `(path, line)` key regardless of
  which one arrives first. The `[0.6.2]` fix below only handled the case
  where the real record arrived first; when the zero-count "ghost" record
  arrived first instead, it was summed with the real record that followed
  it, silently reproducing the exact halved-ratio bug `[0.6.2]` was meant to
  eliminate. See `docs/ADRs/ADR-SymmetricDuplicateCoverageHandling.md`.
- File-based `#[cfg(test)] mod name;` test submodules (test code split into
  its own sibling file, as opposed to an inline `#[cfg(test)] mod name {
  ... }` block) are now excluded from function discovery. Previously only
  the inline form was recognized — the `#[cfg(test)]` gate lives on the
  `mod` statement in the *parent* file, which `FileWalker` had no way to see
  while walking the child file on its own, so a file-based test submodule's
  functions were counted as production code identical to real shipped
  functions. See `docs/ADRs/ADR-CrossFileTestModuleExclusion.md`.
- `while` conditions and `match` arm guards no longer count each `&&`/`||`
  operator twice toward cognitive complexity. A textually identical `if`
  condition was already scored correctly (once per operator); `while` and
  match guards separately re-added the same operators through a redundant
  code path. See `docs/FORMULA.md`.
- License headers across every `.rs` source file and both `scripts/*.ps1`
  gate scripts are now uniformly `MIT`, matching `Cargo.toml`/`LICENSE` and
  the `grip`/`braintax` sibling tools' convention. Source files previously
  carried a `MIT OR Apache-2.0` dual-license header and the stage scripts a
  pure `Apache-2.0` header, neither of which matched the project's actual
  single MIT license.

### Changed

- **Breaking (library surface only, not the CLI):** `App` is now built from
  five injected traits — `PackageResolver`, `FunctionDiscovery`,
  `CoverageProvider`, `Scorer`, `Reporter` (all under `traits/`) — rather
  than calling `manifest`/`source`/`coverage`/`report` modules directly.
  `App::new(config)` wires the real implementations
  (`CargoPackageResolver`/`SourceFunctionDiscovery`/`LlvmCovProvider`/
  `DefaultScorer`/`StdoutReporter`); `App::with_deps(...)` takes all five as
  explicit parameters for callers that need to substitute one. `model.rs`
  (seven type definitions in one file) is now one file per type
  (`config.rs`, `package_context.rs`, `source_function.rs`,
  `coverage_record.rs`, `verdict.rs`, `function_report.rs`,
  `project_report.rs`), and `manifest.rs`/`source.rs`/`report.rs` are
  renamed to `cargo_package_resolver.rs`/`source_function_discovery.rs`/
  `stdout_reporter.rs` to match the struct each now holds. CLI flags,
  console/JSON output shape, and exit-code semantics are all unchanged.
- `app::compute_crap_score`/`app::classify` (bare free functions) are now
  `CrapFormula::score`/`CrapFormula::classify` (`crap_formula.rs`);
  `app::project_fails` is now `Config::fails` (`config.rs`); the
  project-metrics aggregation is now `DefaultScorer::project_metrics`
  (`default_scorer.rs`); exit-code selection is now
  `ProjectReport::exit_code` (`project_report.rs`). The formulas themselves
  are unchanged.
- **Breaking (library surface only, not the CLI):** `file_walker.rs`'s AST
  item-visiting logic — `visit_item`/`visit_module`/`record_function` and
  the delegation into `ImplCollector` — is now `ItemVisitor`
  (`item_visitor.rs`), constructed once per file from `package`/`path_key`/
  `relative_file`/`module_prefix` rather than threading them through every
  call. `FileWalker` itself is now filesystem-walking only
  (`process_source_root`, `collect_parsed_files`, path/module-prefix
  helpers). `normalize_path` moved to its own `normalize_path.rs` module:
  `crap4rust::normalize_path::normalize_path`, not
  `crap4rust::file_walker::normalize_path`.

### Added

- `CLAUDE.md`, `docs/ADRs/` (four ADRs plus an index), `docs/FORMULA.md`,
  `docs/ARCHITECTURE.md`, and `OPEN_POINTS.md`, matching the `grip`/
  `braintax` sibling tools' documentation depth.
- Dedicated test files for every new/split source file, including direct
  unit coverage for `DefaultScorer`'s project-metrics aggregation and
  `TestModuleRegistry`'s resolution rules, neither of which had direct
  tests before (only indirect, CLI-level coverage). 164 tests total, up
  from 129 at the start of this cleanup.
- Previously crate-internal (`pub(crate)`) items are now `pub` across the
  library, and free functions that were really a struct's own concern
  (e.g. `SourceRootCollector::is_selected_target`) are consolidated into
  their owning `impl` block instead of standing alone.
- Direct unit tests for `ItemVisitor`, `ImplCollector`'s associated
  functions (`qualified_name`/`start_line`/`end_line`/`collect`/
  `visit_impl`), `Export`'s deserialization shape, and
  `SourceRootCollector::is_selected_target` — surface the widened
  visibility above made testable without a full CLI run. 180 tests total,
  up from 164.

## [0.6.2] - 2026-05-02

### Fixed

- `from_records` now skips zero-coverage duplicate function records when a
  non-zero record already exists for the same (path, line) key. LLVM coverage
  can emit multiple function records for the same source — one with actual
  execution counts and one with all-zero counts. Previously both were
  aggregated, halving the coverage ratio (e.g., 50% for `Protocol::decide`
  despite full branch coverage). The zero-count ghost record is now discarded.

## [0.6.1] - 2026-05-02

### Fixed

- `match_function_coverage` now aggregates all coverage regions within a
  function's line span instead of returning only the single nearest region.
  Previously, functions with multiple coverage regions (e.g., `if let` /
  `else if` / `else` chains) had inaccurate coverage ratios because only
  one region was counted.

## [0.6.0] - 2026-04-26

### Added

- `--output-format json` for structured CI-friendly output
- `--warn-threshold` CLI argument to set the warning threshold independently (default 20.0)
- `src/complexity.rs` — cognitive complexity scoring extracted from `source.rs` into its own module
- `tests/complexity_tests.rs` — 10 direct tests parsing Rust code via `syn`
- `tests/app_tests.rs` — 20 pure logic tests with AAA structure
- `tests/source_tests.rs` — full-stack complexity integration tests (renamed from `complexity_tests.rs`)
- `tests/all_tests.rs` plumbing with `autotests = false`
- `tests/fixtures/mod.rs` — CLI fixture tests organized under `tests/fixtures/`

### Changed

- JSON output format via `--output-format json` produces structured report with all fields
- `source.rs` reduced from 34 to ~20 functions after complexity extraction
- Test files follow `<source>_tests.rs` naming convention
- All tests follow AAA (Arrange / Act / Assert) structure
- 69 tests total: 28 fixture + 20 app logic + 11 source + 10 complexity

### Fixed

- License link in README (was broken `LICENS`, now `LICENSE`)

## [0.5.1] - 2026-04-27

### Added

- `--warn-threshold` CLI argument to set the warning threshold independently of the crappy threshold
- Integration test verifying custom `--warn-threshold` value appears in the output message

### Changed

- `--warn-threshold` is no longer hardcoded at 20.0; defaults to 20.0 but is now configurable via CLI

## [0.5.0] - 2026-04-20

Fifth public release.

### Added

- Regression coverage ensuring try-operator propagation does not contribute to reported complexity

### Changed

- Try-operator propagation with `?` is no longer counted as cognitive complexity in CRAP scoring
- Builder-style error propagation now scores based on actual control-flow structure rather than `?` usage

## [0.4.0] - 2026-04-20

Fourth public release.

### Added

- Regression coverage ensuring workspace manifests default to analysing all workspace members when `--package` is omitted
- Regression coverage ensuring explicit `--package` selection still overrides the all-members workspace default
- Regression coverage for aggregate workspace reporting and automatic coverage generation under the new default package-selection behavior

### Changed

- Default package resolution now selects all workspace members for multi-package workspaces when `--package` is not provided
- Workspace-scope reporting and automatic coverage generation now follow the resolved all-members default instead of requiring explicit package selection

## [0.3.0] - 2026-04-06

Third public release.

### Added

- `--features` flag for passing Cargo feature flags to the coverage build
- `--all-features` flag to activate all features during the coverage build
- `--no-default-features` flag to disable default features during the coverage build
- `--include-test-targets` flag to include test targets in function discovery
- `--exclude-path` flag (repeatable) to omit specific source paths from analysis

## [0.2.0] - 2026-03-14

Second public release.

### Added

- Regression coverage for root-package-only automatic coverage generation
- Regression coverage ensuring non-production test targets are excluded by default
- Regression coverage ensuring `#[cfg(test)]` modules inside `src/` are excluded from discovery
- Regression coverage ensuring normal successful runs remain silent on stderr

### Changed

- Automatic `cargo llvm-cov` generation now follows the resolved package selection instead of raw CLI package flags
- Coverage matching now falls back from exact function start-line matches to the nearest matching line within the discovered function span
- Source discovery now filters out non-production targets and excludes test-only code paths more aggressively

## [0.1.0] - 2026-03-14

First public release.

### Added

- Cargo subcommand packaging as `cargo-crap4rust`
- Console CRAP report for Rust functions
- Internal cognitive-complexity scoring
- Automatic `cargo llvm-cov` JSON generation when coverage input is omitted
- Support for explicit precomputed coverage files
- Workspace package selection with repeated `--package`
- Combined multi-package reporting
- Threshold-based exit behavior with `--strict` and `--warn-only`
- Integration-test coverage for the Phase 1 command-line workflow

### Published

- Initial crates.io release of `cargo-crap4rust`

[Unreleased]: https://github.com/umbgtt10/crap4rust/compare/v0.11.0...HEAD
[0.11.0]: https://github.com/umbgtt10/crap4rust/releases/tag/v0.11.0
[0.10.0]: https://github.com/umbgtt10/crap4rust/releases/tag/v0.10.0
[0.9.0]: https://github.com/umbgtt10/crap4rust/releases/tag/v0.9.0
[0.8.2]: https://github.com/umbgtt10/crap4rust/releases/tag/v0.8.2
[0.8.1]: https://github.com/umbgtt10/crap4rust/releases/tag/v0.8.1
[0.8.0]: https://github.com/umbgtt10/crap4rust/releases/tag/v0.8.0
[0.7.0]: https://github.com/umbgtt10/crap4rust/releases/tag/v0.7.0
[0.6.2]: https://github.com/umbgtt10/crap4rust/releases/tag/v0.6.2
[0.6.1]: https://github.com/umbgtt10/crap4rust/releases/tag/v0.6.1
[0.6.0]: https://github.com/umbgtt10/crap4rust/releases/tag/v0.6.0
[0.5.1]: https://github.com/umbgtt10/crap4rust/releases/tag/v0.5.1
[0.5.0]: https://github.com/umbgtt10/crap4rust/releases/tag/v0.5.0
[0.4.0]: https://github.com/umbgtt10/crap4rust/releases/tag/v0.4.0
[0.3.0]: https://github.com/umbgtt10/crap4rust/releases/tag/v0.3.0
[0.2.0]: https://github.com/umbgtt10/crap4rust/releases/tag/v0.2.0
[0.1.0]: https://github.com/umbgtt10/crap4rust/releases/tag/v0.1.0
