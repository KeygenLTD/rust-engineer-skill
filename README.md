# Rust Engineer Skill

**Rust-first engineering. Evidence before delivery.**

[![Native Rust CI](https://github.com/KeygenLTD/rust-engineer-skill/actions/workflows/rust-engineer.yml/badge.svg?branch=main)](https://github.com/KeygenLTD/rust-engineer-skill/actions/workflows/rust-engineer.yml) [![Rust 1.80+](https://img.shields.io/badge/Rust-1.80%2B-dea584)](https://www.rust-lang.org/) [![MIT](https://img.shields.io/badge/license-MIT-blue)](LICENSE)

Rust developer tooling for AI coding agents, formal verification, mutation testing, property-based testing, security auditing and end-to-end validation.

An open-source fork of [100x Engineer Skill](https://github.com/DeadInternetStudios/100x-engineer-skill) by Dead Internet Studios, extended by Keygen LTD for production-focused Rust development.

## Current development

- Native, dependency-free Rust verification CLI: formatting, build, Clippy, workspace and documentation tests.
- Release checks: RustSec audit, cargo-deny, cargo-mutants, named Kani proofs and named E2E integration tests.
- Fail-closed behavior on command errors, missing tools, missing evidence targets and zero passing E2E tests.
- Native Rust verification ledger inspection: status, code coverage mapping and uncovered Rust file detection.
- Original 100x CLI, ledger editing, agent skills and review pipeline retained for compatibility (Node.js 22+).
- [Full Rust migration status](docs/rust-migration.md): Node.js has not yet been removed. GitHub language statistics reflect the actual retained source code.
- Rust-specific agent instructions: [rust-skill/SKILL.md](rust-skill/SKILL.md).

This is an initial development version. See [Rust gate documentation](docs/rust-engineer.md) for supported behavior and limits. Passing a gate does not alone establish production readiness.

## Install the Rust gate

```sh
git clone https://github.com/KeygenLTD/rust-engineer-skill.git
cd rust-engineer-skill
cargo install --locked --path rust-engineer
```

Run from your target Rust workspace:

```sh
rust-engineer check
rust-engineer verify status
rust-engineer verify gaps
rust-engineer --help
```

The verification commands require an existing property ledger. The native CLI runs without Node.js; the inherited agent orchestration still requires it.

For the inherited tools and skills, see the [original documentation](https://github.com/DeadInternetStudios/100x-engineer-skill/tree/db57003588b2dd3804b77534eeb21252738b9e93/docs). Do not mistake upstream badges, releases or audit results for results of this fork.

## Türkçe

Rust odaklı gerçek yazılım geliştirme ve doğrulama aracı. Hatalı veya eksik kontroller yayın adımını engeller. Kani, Cargo Mutants, Clippy, Cargo Audit ve Cargo Deny ile gerçek testler çalıştırılır. Araç canlı dağıtım yapmaz; üretim doğrulaması ayrıca kanıtlanmalıdır. Kurulum ve sınırlar için [teknik dokümantasyona](docs/rust-engineer.md) bakın.

## License

MIT. Original copyright, [LICENSE](LICENSE) and [NOTICE.md](NOTICE.md) are retained. This fork is not affiliated with the original author. Upstream source: https://github.com/DeadInternetStudios/100x-engineer-skill at commit db57003588b2dd3804b77534eeb21252738b9e93.
