# Rust Engineer Skill

![Rust Engineer Skill — native Rust verification for AI coding agents](docs/images/rust-engineer.svg)

**Native Rust engineering. No Node.js runtime. Evidence before delivery.**

[![Native Rust CI](https://github.com/KeygenLTD/rust-engineer-skill/actions/workflows/rust-engineer.yml/badge.svg?branch=main)](https://github.com/KeygenLTD/rust-engineer-skill/actions/workflows/rust-engineer.yml) [![Rust 1.80+](https://img.shields.io/badge/Rust-1.80%2B-dea584)](https://www.rust-lang.org/) [![MIT](https://img.shields.io/badge/license-MIT-blue)](LICENSE)

**An agent skill for Codex, Claude Code, Cursor, Grok, OpenCode, Pi, DeepSeek Harness Desktop, DeepSeek-TUI, Hermes Agent, Google Antigravity, Gemini CLI, Qwen Code, GitHub Copilot CLI and OpenClaw.** Turn a software request into Rust implementation, testable requirements, formal verification, mutation testing, security audits and real end-to-end evidence. The skill instructs your coding agent to perform the work; the native Rust CLI executes verification commands and blocks failed checks.

An independently implemented native Rust engineering toolkit maintained by Keygen LTD, originally derived from [100x Engineer Skill](https://github.com/DeadInternetStudios/100x-engineer-skill). Upstream MIT attribution is retained; the Rust CLI does not invoke upstream code.

## AI coding agents

| Agent | Native skill installation |
|---|---|
| OpenAI Codex | `rust-engineer install --agent codex` |
| Claude Code | `rust-engineer install --agent claude` |
| Cursor | `rust-engineer install --agent cursor` |
| Grok | `rust-engineer install --agent grok` |
| OpenCode | `rust-engineer install --agent opencode` |
| Pi | `rust-engineer install --agent pi` |
| DeepSeek Harness (Desktop / CLI) | `rust-engineer install --agent deepseek` |
| DeepSeek-TUI | `rust-engineer install --agent deepseek-tui` |
| Hermes Agent | `rust-engineer install --agent hermes` |
| Google Antigravity | `rust-engineer install --agent antigravity` |
| Gemini CLI | `rust-engineer install --agent gemini` |
| Qwen Code | `rust-engineer install --agent qwen` |
| GitHub Copilot CLI | `rust-engineer install --agent copilot` |
| OpenClaw | `rust-engineer install --agent openclaw` |
| Shared agent skills folder | `rust-engineer install --agent agents` |

Install the native executable first (see below). Restart or refresh your agent's skill discovery, select the `rust-engineer` skill, and give it your task. In Codex, select it using the skill picker or `$rust-engineer` where supported. In Claude Code use `/rust-engineer` where supported. For other hosts select the installed skill through their own interface, or explicitly reference its SKILL.md file.

Example prompt:

> Use rust-engineer to implement authentication in this Rust project. Implement real behavior, test permission boundaries and session revocation, prove the relevant invariants with Kani, run mutation and end-to-end checks, and report failures without claiming readiness.

The native installer writes a real SKILL.md file to the selected agent directory, without Node.js. It does not install or launch the agent, provision API access, or automatically verify the agent has discovered the skill. See [agent paths and upstream documentation](docs/agents.md). DeepSeek Harness Desktop uses the `deepseek` target; DeepSeek-TUI uses the separate `deepseek-tui` target. File installation and preservation are covered by automated tests; actual agent sessions and host-specific invocation have not yet been tested end to end.

### 48 agent installation targets

Also supported by the native installer: Kimi Code CLI, Cline, Windsurf, Roo Code, Kilo Code, Kiro CLI, JetBrains Junie, Amp, Replit, Zed, Warp, Continue, Goose, OpenHands, Factory Droid, Devin for Terminal, Trae, Augment, MiniMax Code, Mistral Vibe, Qoder, Crush, Tabnine CLI, IBM Bob, AiderDesk, CodeBuddy, Deep Agents, Rovo Dev, iFlow CLI, Zencoder / Zenflow, Neovate, Command Code, CodeArts Agent, Sarvam Code. See the [complete agent list and install commands](docs/agents.md#additional-native-installation-targets), or run `rust-engineer agents`. The count excludes the generic shared-directory target; it describes installer targets, not independently validated live agent integrations.

## What the skill does

1. Reads the project and derives acceptance criteria from your prompt.
2. Implements real Rust functionality and regression tests.
3. Records behavioral properties in the verification ledger, runs checks and detects stale evidence.
4. Plants an explicit defect in a temporary source copy to confirm a check catches it.
5. Runs the release verification commands with real project-specific proof harnesses and integration tests.
6. Reports what passed, failed or remains unverified. It never treats a screenshot, successful compilation or missing evidence as production proof.

## Current development

- Native Rust verification CLI with zero external Rust crate dependencies: formatting, build, Clippy, workspace and documentation tests.
- Release checks: RustSec audit, cargo-deny, cargo-mutants, named Kani proofs and named E2E integration tests.
- Fail-closed behavior on command errors, missing tools, missing evidence targets and zero passing E2E tests.
- Native Rust verification ledger: initialization, property editing, execution, history, coverage and stale evidence detection.
- Explicit mutation evidence generation in an isolated file copy and native agent skill installation/removal.
- Standalone native CLI, skill installer, property ledger, mutation evidence and verification reporting; no JavaScript or Node.js in the current source tree.
- Native workflow: project brief, acceptance checks, decisions, deadline, real external reviewer command, bounded watchdog, Chromium viewport galleries, real candidate comparison, reusable archived runs and finish report. [Workflow commands](docs/workflow.md).
- [Migration scope](docs/rust-migration.md): original 100x source is preserved on the legacy branch; some advanced modes do not yet have full parity.
- Rust-specific agent instructions: [rust-engineer/skills/rust-engineer/SKILL.md](rust-skill/SKILL.md).

This is an initial development version. See [Rust gate documentation](docs/rust-engineer.md) for supported behavior and limits. Passing a gate does not alone establish production readiness.

## Install the Rust gate

```sh
git clone https://github.com/KeygenLTD/rust-engineer-skill.git
cd rust-engineer-skill
cargo install --locked --path rust-engineer
```

Run from your target Rust workspace:

```sh
rust-engineer doctor
rust-engineer check
rust-engineer verify init
rust-engineer verify status
rust-engineer verify gaps
rust-engineer report
rust-engineer --help
```

Add real property definitions and run them before checking ledger status; an empty or unproven ledger correctly fails. The native CLI and skill run without Node.js. Your chosen agent provides coding and optional browser/reviewer capabilities.

For the previous 100x-based distribution, see the [legacy branch](https://github.com/KeygenLTD/rust-engineer-skill/tree/legacy/100x-node).

## Türkçe

[Türkçe kurulum ve kullanım kılavuzu](README.tr.md).

## License

MIT. Original copyright, [LICENSE](LICENSE) and [NOTICE.md](NOTICE.md) are retained. This fork is not affiliated with the original author. Upstream source: https://github.com/DeadInternetStudios/100x-engineer-skill at commit db57003588b2dd3804b77534eeb21252738b9e93.
