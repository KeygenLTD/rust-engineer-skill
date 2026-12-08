# Native Rust verification gate

The fork preserves the original 100x Node.js CLI and skills; the new native tool is independent and has no Rust crate dependencies. Existing 100x functionality is not yet ported to Rust.

## Install locally

From a checked-out copy of this fork:

```sh
cargo install --locked --path rust-engineer
```

Install Rust stable, rustfmt and Clippy using rustup. Install cargo-audit, cargo-deny, cargo-mutants and Kani from their official documentation, reviewing and pinning tool versions in your environment. The gate never installs tools automatically.

## Use

From the target Cargo workspace (not this fork unless testing this tool):

```sh
rust-engineer check
rust-engineer release --harness rules::proof --e2e myapp:real_e2e
```

The second example names illustrative targets: supply real proof harnesses and integration test targets that exist in your project. Repeat either option for multiple targets. Use an isolated test environment with real dependencies; do not provide production credentials. A committed Cargo.lock is required. Release requires a clean Git worktree, and checks HEAD again before reporting success. Save stdout/stderr in CI or outside the repository.

The quick gate runs formatting, compilation, Clippy with warnings denied, workspace tests and documentation tests. Release additionally runs RustSec audit (warnings denied), cargo-deny, named Kani proofs, mutation testing and named Cargo integration tests. A nonzero exit or unavailable tool blocks the gate. A zero-test E2E result or no caught mutations blocks release. Mutation evidence is stored in a new temporary directory printed by the tool; inspect missed, timed-out and unviable mutants.

The release gate intentionally does not deploy or claim production readiness. It cannot determine whether a named integration test uses real infrastructure, whether harnesses cover every requirement, or whether all feature combinations are valid. The all-features policy can require a different feature matrix in some projects; that configuration support is not implemented yet. Run all relevant platform/device tests separately. The tool does not sandbox untrusted project code, and subprocesses inherit the environment; run only trusted projects with isolated test credentials.

For property-based testing, use Proptest in the target project's dev-dependencies and call production functions from properties. Keep seeds and regression cases. The tool runs those tests with Cargo; it does not generate properties or prove them by itself.

For agents, use `rust-engineer install --agent codex` (also claude, cursor, grok, opencode, pi, agents). This installs the embedded Rust skill file, not the agent itself. The native installer has automated file-installation tests; actual agent discovery and execution are not yet tested. The original 100x suite retains its separate installer.

Upstream: https://github.com/DeadInternetStudios/100x-engineer-skill (MIT). Original license and notices are retained.
