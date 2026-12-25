# Crap4Rust

## Meaning

`crap4rust` is a cargo subcommand that computes CRAP (Change Risk Anti-Patterns)
scores for Rust functions — a composite of cognitive complexity and test
coverage that flags code which is both complex and under-tested.

It is self-contained.

## Boundary Rule

This repository is **SELF-CONTAINED**.

The LLM **SHALL NOT cross its boundaries without asking**.

That means:
- do not inspect, edit, or rely on files outside `crap4rust/` unless the user explicitly asks
- do not pull assumptions from sibling repositories or crates
- do not propose cross-repository changes by default

## Quality Gates

### Mandatory after every change to `src/` or `tests/` of any crate in the workspace

Run gates:

`just stage1`
`just stage2`

If either gate is not green, the work is not complete.

Stage 1 is formatting, clippy and tests. It is cargo built-ins plus
`cargo-llvm-cov`: this repository is the coverage tool, so its validation tests
drive the built binary through the path that generates coverage, and a checkout
without that install fails stage 1 rather than stage 2. Stage 2 is
`cargo xtask stage2`, which runs serge4rust's technology-free gate and then
ten installed cargo subcommands, in this order:

| gate | asks |
|---|---|
| Technology-free core | does `core` still touch no technology |
| `cargo stern4rust` | do the house coding rules hold |
| `cargo grout4rust` | do the house design rules hold |
| `cargo shuck4rust` | do the house test rules hold |
| `cargo shear` | is every declared dependency used, in the section that uses it |
| `cargo octopus4rust` | does any struct holding injected collaborators write two of them on one path in more methods, or tangle them more, than a threshold or its baseline allows |
| `cargo mudball4rust` | does every dependency, between files and between crates, follow the folder tree as one DAG, and has no crate grown more entangled |
| `cargo dry4rust` | did this change add duplicated code |
| `cargo crap4rust` | is any function complex and untested |
| `cargo twin4rust` | does every source file have a mirrored test file |
| `cargo iceberg4rust` | is any file's private implementation risk too high |
| `cargo deny` | do the dependencies carry an advisory, a refused licence or a foreign source |

Every gate, the stage that runs them in order and stops at the first failure,
the command runner, the failures they report, crap4rust's JSON report and the
commit scoring come from serge4rust, the house's gates as a library: crates.io
`serge4rust = "0.3.7"`, declared in `[workspace.dependencies]`. `xtask` keeps
`src/main.rs` alone -- which gates each stage runs, in what order, and this
repository's constants: the packages, the thresholds, the boundary's rule,
dry4rust's exclusions, baseline and floor, cargo-deny's three fetches. A gate
that needs a change is changed in serge4rust and released, then taken here by
its version; it is never patched in place.

Stage 1 does not move the lock file. `just ripe` plans each compatible move,
and the round applies it under both stages: a `cargo update` inside them would
move more than the upgrade they are checking.

The technology-free gate runs **first**. It is serge4rust's -- no tool to
install -- and asks three things of `core`: that its manifest names only
`proc-macro2` and `syn`, in any section (read from `cargo metadata --no-deps`;
a package missing from the metadata fails); that `core/src/lib.rs` carries
`#![no_std]` and `#![forbid(unsafe_code)]`, which hand `core/src` to the
compiler; and that no file under `core/src` or `core/tests` reaches
`std::{env,fs,io,net,os,process}`, a printing macro, a file-system method of
`Path` or `extern crate std`, read with syn so a string literal is data. The
`core/src` scan is a backstop to the compiler; `core/tests`, where std is
linked, depends on it. Calls inside a macro's arguments are not seen, and a
method of one's own named like a file-system one would be flagged. Its fix is
moving code into `cli`, which changes what every gate behind it measures, and
it takes a second.

stern4rust runs **second** because its corrections are renames, file moves and
directory splits: a layout it is about to reject is a layout the others would
have measured for nothing. Its findings are also the cheapest to act on.

cargo-shear runs **third**: its corrections edit manifests only -- a
dependency removed, or moved to the section that uses it -- so they change
nothing the gates behind it measure, and it takes a second. It runs `--locked`,
reading the lock file and never writing it, and `--deny-warnings`, so an
optional dependency no feature's code uses fails as an unused one does. A
dependency it cannot see used -- linked only for what it provides, declared
only to switch on a feature, used only by generated code -- goes in
`[package.metadata.cargo-shear] ignored`, and the gate refuses an entry without
its reason in the same table's `reasons`; there are none today. Pinned at
1.14.0, as CI installs it.

octopus4rust runs **after cargo-shear** and before mudball4rust, for
stern4rust's reason: its corrections move methods off a struct and create
files, which the folder rule then measures. It reads every member and measures
each struct holding injected collaborators -- its arms -- by its crossings, the
methods whose path writes two arms, and its knot, the arms each method writes
beyond the first, and fails on a figure at a threshold (the tool's defaults) or
above `octopus4rust-baseline.json`. No struct reached one when the gate arrived
(2026-12-25), so there is no baseline file.

mudball4rust runs **after cargo-shear**, whose corrections drop dependencies
it reads, and before dry4rust, for stern4rust's reason: its corrections are
files moved between folders and dependencies dropped. It reads every member and
holds each import between a crate's files, and each dependency between the
workspace's crates -- dev-dependencies included -- to one DAG that follows the
folder tree: a subfolder never imports its parent folder's own files, and no
folder's entries depend on each other in a loop. It ranks each crate and the
workspace by NCCD, each file counted as its functions, and fails on an offence
or a figure beyond `mudball4rust-baseline.json`. The repository reached zero
offences when the gate arrived (2026-12-25): the records each port speaks
moved into `core/src/traits/` beside it, the five seams `App` runs on beside
their implementations, `App` up to the crate's root, and cli's `CargoConfig`
into `system/`. The baseline holds no offence, only the figures. Re-record it
only to record figures lower, with the owner's permission:
`cargo mudball4rust --write-baseline`.

`dry4rust` runs **after mudball4rust** for the same reason: removing a duplicate moves code
between files, which changes what the three behind it measure. It makes one run
from the workspace root over both published crates' sources, so a copy from one
into the other is seen, with `xtask`, `validation`, `fixture`, `core/tests` and
`cli/tests` excluded -- each by its full path, joined a component at a time,
because dry4rust matches an exclusion as a substring of a file's path; tests
repeat their arrangement by design -- and checks with zero ceilings against
`dry4rust-baseline.json`, the duplication already there
when the gate arrived. So it fails on what a change adds, not on what it
inherited; a duplicate removed is admitted, a copy added to a recorded group is
not.

It counts only code units of 25 AST nodes or more, the floor the family gates
at. The baseline holds no group. The one it was recorded with --
`App::with_deps`, now `App::new`, and `ImplCollector::new`, two constructors
that each store their arguments field by field -- is a plain constructor,
`Self { a, b, c, d }`, and the installed dry4rust (0.5.0) leaves plain
constructors out of what it compares (ADR-PlainConstructorsAreTheStructsShape,
in dry4rust): each is its struct's shape, not copied logic.

Re-record the baseline only to drop groups that are gone, never to admit new
ones, and at the same floor -- a baseline matches only at the floor it was
recorded at: `cargo dry4rust --path "$PWD" --exclude "$PWD/xtask" --exclude "$PWD/validation" --exclude "$PWD/fixture" --exclude "$PWD/core/tests" --exclude "$PWD/cli/tests" --min-nodes 25 --baseline "$PWD/dry4rust-baseline.json" baseline`.

No `.dry4rust-ignore.toml` is kept. The one there was, at the root dry4rust
scans from -- the only place it reads one -- held two fingerprints of plain
constructors, bridging until dry4rust left them out: `App::new`,
`ImplCollector::new` and `ProjectReport::new` one group, `CoverageRecord::new`
and `ItemVisitor::new` the other. On 0.5.0 both matched nothing, and
`cargo dry4rust cleanup` removed them as stale.

All the house rules -- cargo-stern4rust 0.29.0's, cargo-grout4rust 0.2.0's and
cargo-shuck4rust 0.2.0's -- apply to every
workspace member, with nothing skipped, nothing selected and nothing
unconfigured: `stern4rust.toml` holds no `skip`, no `rules` and no per-package
section. `docs/header.txt` holds the three-line header every `.rs` file carries
and `stern4rust.toml` names it -- in the config rather than the gate script, so
a hand-run of `cargo stern4rust` checks exactly what the gate checks. The gate passes all four members by name,
which is the same set a bare `cargo stern4rust` at the root scans.

cargo-deny runs **last**, and is the one gate that can turn red with nothing
changed: its advisories come from the RustSec database, so a newly published
one fails an untouched checkout, and it fetches that database over the network.
That is the point of it, and running last keeps it from hiding what the house
gates say about a change. `deny.toml` is the same file in every *4rust
repository and slotgate: licences MIT, Apache-2.0 and Unicode-3.0 -- the union
of what their trees carry -- crates.io as the only source, duplicate versions a
warning, and a wildcard requirement refused except a path dependency in an
unpublished crate. An accepted advisory goes in `[advisories] ignore` with its
id and its reason. The gate fetches the advisory database first, on its own and
up to three times, then checks `--frozen` -- locked and offline -- so a fetch
that keeps failing reports the gate as unable to run, never as an advisory
found. It decodes cargo-deny's exit code, one bit per failed check, into the
checks' names; a `deny.toml` it cannot read exits 1, as advisories does, and the
streamed output says which.

`cargo install just`
`cargo install cargo-stern4rust`
`cargo install cargo-grout4rust`
`cargo install cargo-shuck4rust`
`cargo install cargo-octopus4rust`
`cargo install cargo-mudball4rust`
`cargo install cargo-dry4rust`
`cargo install cargo-crap4rust`
`cargo install cargo-twin4rust`
`cargo install cargo-iceberg4rust`
`cargo install --locked cargo-shear --version 1.14.0`
`cargo install --locked cargo-deny --version 0.20.2`
`cargo install cargo-llvm-cov`
`rustup component add llvm-tools`

`cargo-llvm-cov` is crap4rust's own coverage backend rather than a house tool,
and stage 1 needs it too, not only stage 2: the validation tests drive the built
binary through the path that generates coverage. A missing install now names
itself -- `LlvmCovFailure` reads cargo's own "no such command" off stderr and
answers with the install line, instead of the bare
`cargo llvm-cov failed with exit code Some(101)` it used to report.

The gates are a `justfile` plus an `xtask` workspace member, not scripts: one
entry point that behaves the same on Linux, Windows and macOS, and gate
orchestration in Rust rather than shell text-parsing. The CRAP gate reads
crap4rust's `--output-format json` instead of matching a regex against its
table, and names every offending function when it fails.
`.github/workflows/ci.yml` runs both stages on all three platforms for every
pull request and every push to `main`.

The CRAP gate measures this repository with the *published* crap4rust rather
than the binary in the working tree, which is what the PowerShell gate did and
what keeps a regression in the tree from hiding itself.

The measuring gates -- CRAP, mirrored tests, file risk -- take the two
published crates by name, `--package crap4rust-core --package cargo-crap4rust`
against the workspace manifest, which is what keeps validation and xtask out of
them. The house-rules gate is not: it holds every workspace member to every
rule.

- `fixture/` holds deliberately-crappy analysis inputs. They are `exclude`d
  from the workspace, so no gate and no `cargo test` ever compiles them.
- `validation/` holds the end-to-end tests that drive the built binary against
  those fixtures. It **is** a workspace member, so the root `cargo test` runs
  all of it. Its tests answer to the whole tool rather than to any one source
  file in `core/` or `cli/`, so the measuring gates leave it alone; the binary
  they drive is cli's. Its `src/` is the
  apparatus those tests share -- `Fixture` locates a crate under `fixture/`,
  `Source` finds the line a fixture function starts on, `Binary` finds the
  built `cargo-crap4rust` -- and each test file is named for the apparatus it
  is built on, which is what lets `paired-test-file` hold there without the
  skip it used to need. `Binary` takes the binary from the profile's
  directory in the target directory, failing with the build to run if it is
  not there; `TargetDirectory` asks `cargo metadata --no-deps` -- through
  `$CARGO`, else `cargo` -- for that directory, once per test process
  (`target_constants::TARGET_DIRECTORY`). cargo sets `CARGO_BIN_EXE_<name>`
  only for the binary's own package, cargo 1.100 moved the test executables,
  and `CARGO_TARGET_TMPDIR` is in the build directory, which
  `build.build-dir` can move away from the target directory, so none of them
  is read. `cargo test --workspace` builds the binary before any test runs.

### The stages are ripe4rust's gates

The root `Cargo.toml` declares both stages as the gates an upgrade must pass,
so ripe4rust can judge an upgrade ripe rather than ask:
`[workspace.metadata.ripe4rust] gates = ["just stage1", "just stage2"]`.
`just ripe` runs `cargo ripe4rust plan`, which reports the plan and applies
nothing: an upgrade being available is no breakage. An upgrade held back is a
pin in `[workspace.metadata.ripe4rust.pins]`, at the end of the root
`Cargo.toml`, with its reason and the day to look at it again, as
`cargo ripe4rust hold` prints it; none is held today. Beside the gates,
`published = ["crap4rust-core"]` names the crates others depend on as
libraries: `crap4rust-core` alone, for `cargo-crap4rust`'s library,
`crap4rust_cli`, is a subcommand's, kept for its own tests.

`cargo install cargo-ripe4rust`

### Every commit carries core's scores

The owner's rule of 2026-11-11: every commit message carries the grip and
braintax of `core`, and their ratio, scored as the commit stages it.
`.githooks/commit-msg` runs `cargo xtask grip-braintax` on the message's file,
which writes the scores in as a paragraph of their own above the trailers:
`core`'s `grip_absolute_total` over its `total_braintax` and their ratio, under
a title naming the releases of `cargo-grip4rust` and `cargo-braintax4rust` --
scores of different releases do not compare. The files under `core/` that the
index holds are exported into a scratch directory and scored there, so nothing
unstaged counts; `cli` and `xtask` are not scored. An amend scores again, in
place of the earlier scores; a message with no words is left alone, so git
still aborts its commit; a scoring that fails stops the commit, and
`--no-verify` skips it, deliberately. Git runs a repository's own hooks only
where a clone asks it to: `just hooks`, once a clone, on each machine.
`cargo xtask grip-braintax` with no file prints the scores.

`cargo install cargo-grip4rust`
`cargo install cargo-braintax4rust`

## Technology-free core

The workspace has four members:

| member | package | what it holds |
|---|---|---|
| `core/` | `crap4rust-core`, library `crap4rust` | the analysis: function discovery, cognitive complexity, the coverage arithmetic, the CRAP formula, scoring, the verdict and the human report. `#![no_std]`, `#![forbid(unsafe_code)]`, depending on `proc-macro2` and `syn` only. Published |
| `cli/` | `cargo-crap4rust`, library `crap4rust_cli`, binary `cargo-crap4rust` | `Args`, the composition root `EntryPoint`, and every adapter: cargo metadata, cargo llvm-cov, the file system, the JSON report. Published |
| `validation/` | `validation` | the end-to-end tests of the binary, above. `publish = false` |
| `xtask/` | `xtask` | gate orchestration, run as `cargo xtask`. `publish = false` |

`cli` depends on `core`, never the reverse; core and cli share the
workspace's `version`, and `[workspace.lints.rust]` forbids `unsafe_code` in
every member and target. Core reaches the machine only through the traits in
`core/src/traits/`: `SourceTree`, `PathKeys`, `WorkspaceReader` and
`CoverageSource`, beside the records they speak; the five seams `App` runs on
sit beside their implementations. A new technology need is
a trait there, an in-memory fake in `core/tests/traits/support/` and an adapter in
`cli/src/system/`, composed in `EntryPoint::run_from_args`. Paths in the core
are `SourcePath`s, `/` their only separator, which cli's `PortablePath`
produces at the edge; what reaches cargo -- manifest path, features, a
coverage file -- stays in cli's `CargoConfig` as `PathBuf`s.

`.cargo/mutants.toml` scopes cargo-mutants, and sentinel4rust, to `core/src`,
each mutant tested by core's own tests only.

A release publishes both crates, `crap4rust-core` first: `cargo publish
--workspace` orders them and skips the members marked `publish = false`.

## Orthogonality, trait surface and cognitive complexity

**When changing productive code, always maximize orthogonality and testable surface through traits, and minimize cognitive complexity.**

Specifically:
- prefer extracting behavior behind traits so individual pieces can be tested and swapped independently
- prefer small, focused methods with a single responsibility over large methods with many branches
- prefer named structs with methods over free functions operating on external state
- when `crap4rust` or a reviewer flags a function as too complex, reduce it by extracting internal structs with methods and adding integration coverage — not by extracting standalone helper functions
- never increase cognitive complexity to pass a test; find the root cause and fix it there
- when introducing a new protocol dependency seam, place the contract in `traits/`, place the protocol-facing state/data model parallel to the protocol, and place the concrete implementation in its own dedicated implementation area
- make constructors depend on traits, not directly on concrete implementations
- ALL dependencies are injected through the SINGLE constructor and stored in the struct
- apply the same split recursively to nested dependencies: trait first, state/data model second, concrete implementation third

## User coding standards

- one object per file; records where record-home puts them
- no unnecessary comments in code
- unit tests are not allowed. Only integration tests are
- consolidate scattered functions inside structs as appropriate
- no `&mut` input parameters; prefer return values
- only use `pub mod` in `mod.rs` and `lib.rs`
- split test files so there is one test file per source file, named `<source file name>_tests.rs`
- in `all_tests.rs`, reference test files one by one without `#[path = ...]`
- apply AAA (`Arrange`, `Act`, `Assert`) structure to tests with blank-line separation between the three sections
- use `// Arrange & Act` if there is no separate `Arrange`
- use `// Act & Assert` if there is no separate `Act`
- add the repository copyright and license header to every Rust source file
- tests should be named as follows `<method under test>_<test description>_<result>`
- do not use fully qualified paths; use `use` imports instead
