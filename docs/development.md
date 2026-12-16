# Developing Shortcut CLI

[Home](../README.md) · [Workflows](workflows.md) · [Template language](../STL_SPEC.md) · [CI](../.github/workflows/ci.yml)

## Build locally

Use stable Rust with Cargo, rustfmt, and Clippy. On Debian or Ubuntu, install
`pkg-config` and `libssl-dev` if the native build needs OpenSSL. Git is used for
worktree discovery and story branches.

```sh
git clone https://github.com/MrFrydae/Shortcut-CLI.git
cd Shortcut-CLI
cargo build --locked
./target/debug/shortcut --help
```

Use the local binary while developing so your shell doesn't pick up a previously
installed release. Run `cargo install --locked --path .` if you want to install
the checkout as `shortcut`.

The build script configures Git's `core.hooksPath` to use [`.githooks`](../.githooks/).
The [pre-commit hook](../.githooks/pre-commit) runs rustfmt, re-stages already
staged Rust files, runs Clippy, and scans for secrets when Gitleaks is installed.
Check your staged diff if you are committing only part of a Rust file.

## Run the checks

The tests use local mock servers and temporary directories. No Shortcut account
or live workspace token is needed for the suite.

```sh
cargo fmt --all --check
cargo clippy --all-targets --all-features --locked -- -D warnings
cargo test --all-targets --all-features --locked
RUSTDOCFLAGS="-D warnings" cargo doc --all-features --no-deps --locked
```

For a shorter cycle, run the affected integration test target, for example
`cargo test --locked --test health`. The [release brief test](../tests/template/run_stl.rs)
executes the [checked-in YAML](../examples/release-brief.shortcut.yml) against
a mock API and checks that the document references the ID returned by the epic request.

## Where a change belongs

| Area | Starting points |
| --- | --- |
| Commands, global flags, and dispatch | [`src/cli.rs`](../src/cli.rs), [`src/main.rs`](../src/main.rs), [`src/commands/`](../src/commands/) |
| Requests and API errors | [`src/api.rs`](../src/api.rs), [`build.rs`](../build.rs) |
| Project discovery and credentials | [`src/project.rs`](../src/project.rs), [`src/auth.rs`](../src/auth.rs) |
| Formatting, tables, and request previews | [`src/output.rs`](../src/output.rs) |
| Template parsing, validation, execution, and sync | [`src/stl/`](../src/stl/), [`stl-schema.json`](../stl-schema.json) |
| Shared test fixtures and helpers | [`tests/support/`](../tests/support/) |

For a new write operation, build the request once and share it between the
preview and the live call. Assert the HTTP method, path, and body with
`wiremock`. Include tests for omitted optional fields and invalid argument
combinations. For list commands, check the response shape against the list
schema before reusing a detail view.

## Refresh the API client

[Progenitor](https://github.com/oxidecomputer/progenitor) generates the Rust
client at build time from the [checked-in OpenAPI snapshot](../spec/shortcut.openapi.json).
A normal build uses the local snapshot. To refresh it, run the following from
the repository root with `curl` and `jq` installed.

```sh
./gen-api.sh
git diff --stat -- spec/shortcut.openapi.json
git diff -- spec/shortcut.openapi.json
```

The [refresh script](../gen-api.sh) downloads the
[Shortcut v3 schema](https://developer.shortcut.com/api/rest/v3/shortcut.openapi.json)
into a temporary directory. It checks for the OpenAPI version, paths, and schemas
before replacing the snapshot.

1. Compare changed operations with the [REST reference](https://developer.shortcut.com/api/rest/v3).
   Pay attention to required fields, nullability, response types, and enum values.
2. Keep compatibility fixes in [`build.rs`](../build.rs) so another refresh can
   reproduce the snapshot. The build already normalizes API errors and tolerates
   certain fields missing from older responses. Multipart upload lives in `src/api.rs`.
3. Update the affected CLI handlers and test fixtures. For template changes, check
   the [validator](../src/stl/validator.rs), [schema](../stl-schema.json), and
   [STL reference](../STL_SPEC.md) together.
4. Run the [quality checks](#run-the-checks) before committing the snapshot.

## Dependencies and releases

[Renovate](../.github/renovate.json5) groups non-major Cargo and GitHub Actions
upgrades for the Monday update window. It enables automatic merging for those
groups and weekly lockfile maintenance. Major versions need dashboard approval.
Vulnerability alerts are handled separately.

Maintainers can preview a version bump with the [release helper](../scripts/release.sh).
Replace the example version with the intended release.

```sh
scripts/release.sh 0.1.0
```

Adding `--confirm` on a clean `main` checkout updates `Cargo.toml`, regenerates
and verifies `Cargo.lock`, builds in release mode, commits the version change,
and **pushes to `main`**.

After CI succeeds on that push, the [release workflow](../.github/workflows/release.yml)
uses the version in the manifest. It skips publication if the tag already exists.
Otherwise, it tags the tested commit and publishes release notes, archives, and
SHA-256 checksums for macOS and Linux on ARM64 and x86-64.
