# Native distribution and migration scope

Main contains only the Rust implementation, its tests, agent skill, documentation and CI. No JavaScript files or Node.js runtime are required. The original upstream-based source and all previous modifications are preserved at [legacy/100x-node](https://github.com/KeygenLTD/rust-engineer-skill/tree/legacy/100x-node).

The native product implements agent skill install/uninstall (48 named targets and a shared directory), Cargo verification, the property ledger lifecycle, coverage gaps, explicit isolated mutation evidence, a ledger report and a release gate. It delegates automatic mutation generation to Cargo Mutants and proofs to Kani. It does not replace the coding agent itself.

Native workflow equivalents now include project brief/acceptance criteria, decision logging, deadlines, foreground reviewer subprocesses, a bounded foreground watchdog, Chromium screenshots and viewport galleries, archived reusable runs, real candidate worktree comparison, and acceptance finish/report. Not ported in full: multi-agent automatic delegation/judging and provider adapters, host-native overnight scheduling, interactive browser actions/DOM checks, automatic prototype generation and provider-managed model bakeoff, legacy installer/plugin registry and other upstream subcommands. These are archived, not represented as working native features. The skill instructs the chosen agent to use its actual reviewer and browser capabilities where available. This is a standalone native distribution, not complete command-for-command parity.

Actual live sessions in every named host, full release checks with real Kani/cargo-mutants/cargo-audit/cargo-deny, and platform/device tests remain separate verification tasks. No claim of production readiness follows from the native test suite alone.

The Cargo package includes its own embedded skill and licensing files, with no third-party crate dependencies. Git, the Rust toolchain and optional feature-specific tools (Kani, RustSec tools, Chromium, external agents) remain real executable prerequisites. The tool does not reimplement or fake these specialized engines.
