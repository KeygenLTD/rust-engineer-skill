# Native distribution and feature scope

The distribution contains the Rust implementation, tests, embedded agent skill, documentation and CI. No JavaScript source or Node.js runtime is required.

The native product implements agent skill install/uninstall (48 named targets and a shared directory), Cargo verification, the property ledger lifecycle, coverage gaps, explicit isolated mutation evidence, a ledger report and a release gate. It delegates automatic mutation generation to Cargo Mutants and proofs to Kani. It does not replace the coding agent itself.

Native workflow equivalents now include project brief/acceptance criteria, decision logging, deadlines, foreground reviewer subprocesses, a bounded foreground watchdog, Chromium screenshots and viewport galleries, archived reusable runs, real candidate worktree comparison, and acceptance finish/report. Not implemented in full: automatic provider-specific delegation/judging and provider adapters, host-native overnight scheduling, interactive browser actions/DOM checks, automatic prototype generation and provider-managed model bakeoff, additional host-specific integrations. These are not represented as working native features. The skill instructs the chosen agent to use its actual reviewer and browser capabilities where available. 

Actual live sessions in every named host, full release checks with real Kani/cargo-mutants/cargo-audit/cargo-deny, and platform/device tests remain separate verification tasks. No claim of production readiness follows from the native test suite alone.

The Cargo package includes its own embedded skill and licensing files, with no third-party crate dependencies. Git, the Rust toolchain and optional feature-specific tools (Kani, RustSec tools, Chromium, external agents) remain real executable prerequisites. The tool does not reimplement or fake these specialized engines.

The native panel runs explicitly configured external reviewers; repair runs a bounded explicit editor command against failing acceptance checks. These are real subprocess workflows, not automatic integrations with every named AI host. Live provider and browser tests remain outstanding.
