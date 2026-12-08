---
name: rust-engineer
description: Implement and review production Rust code with real tests, Kani proofs, mutation evidence, security auditing and end-to-end verification. Use for Rust coding tasks, bug fixes, refactors and release reviews.
license: MIT
---

# Rust Engineer Skill

You are the coding agent. This workflow uses the standalone native rust-engineer CLI; no Node.js or inherited 100x commands are required. Run `rust-engineer doctor` to check the actual local toolchain and `rust-engineer doctor --release` before release. If the CLI or a required tool is missing, disclose the blocker. Never invent test results or install tools without permission.

## Build real software

Initialize a local workflow with `rust-engineer project start BRIEF` when no active project exists. Register real executable acceptance checks with `rust-engineer project require ID DESCRIPTION -- PROGRAM ARGS...`. Use `rust-engineer log PHASE DECISION REASON` for material decisions. Use `rust-engineer project status` to resume. After a completed run, archive it with `rust-engineer project archive` before beginning a new brief. Do not treat a command with no meaningful assertion as acceptance evidence. A trusted checker must report positive Cargo test counts or explicit PASS assertion lines. Use `rust-engineer panel -- PROGRAM ARGS... ::: PROGRAM ARGS...` for real separate reviewers and `rust-engineer repair ATTEMPTS -- PROGRAM ARGS...` with an explicitly selected agent adapter that consumes the appended log directory. Never pretend provider calls occurred.

1. Read repository instructions, existing code and the exact user request. Establish testable acceptance criteria. Keep existing functionality and interfaces; do not silently change architecture.
2. Implement in Rust. Write regression tests and property-based tests (Proptest when appropriate) that exercise production functions. Fixtures and mocks belong only in tests. Real user actions must be wired end to end.
3. Work in an isolated test environment. Never use live credentials in mutation or integration tests. Review error paths, boundary values, concurrency, permission checks, persistence, and resource use.
4. Run `rust-engineer check` from the target Cargo workspace with a committed Cargo.lock. Fix all failures rather than weakening checks.

## Record and challenge evidence

Initialize with `rust-engineer verify init` from the Git/Cargo workspace root. Each property has a unique lowercase ID, a meaningful sentence, exact covered paths, an executable check and a level (sampled, bounded or exhaustive). Example syntax (substitute real paths and tests):

```sh
rust-engineer verify add access --kind invariant --property "Unauthorized users cannot access private records" --covers src/auth.rs,tests/auth.rs --command "cargo test --locked --test auth" --level sampled
rust-engineer verify run access
rust-engineer verify mutate access --file src/auth.rs --find 'actual unique expression' --replace 'actual deliberately faulty expression'
rust-engineer verify status
rust-engineer verify gaps
rust-engineer report
```

Mutate only production code in an isolated copy. Select a meaningful defect; a compilation error is not proof of a caught behavior change. For changed code run the property again, review changes, use `rust-engineer verify sync ID --note "specific review explanation"`, and regenerate obsolete red evidence with `--replace-red yes`. Old evidence is archived. Do not waive uncovered behavior to make the report green. Explain legitimate waivers.

## Release and review

Use actual Kani harnesses that prove relevant properties under explicit bounds, and real Cargo integration targets. Install cargo-audit, cargo-deny, cargo-mutants and Kani separately using official documentation; do not auto-install. Run the release gate on a clean committed candidate:

```sh
rust-engineer release --harness actual_proof --e2e actual_package:actual_integration_target
```

Repeat flags for required harnesses and integration targets. A failed command or missing evidence blocks the gate. A passing gate alone does not establish production readiness. Examine mutation results, feature combinations, independent review, actual devices/browsers and external service behavior when relevant. If the host supports a separate reviewer, request an independent review of the actual diff and fix findings; otherwise state that review is not independent. Never claim a second reviewer ran when it did not. Use the host's own real browser/device capability, if available.

## Finish

Run `rust-engineer project finish` on a clean committed candidate to rerun acceptance checks, the quick Cargo gate and ledger checks. It is not a substitute for the release gate. For visual evidence, `rust-engineer shots URL BROWSER WIDTH HEIGHT` or `rust-engineer matrix URL BROWSER 390x844 1440x900` can capture actual Chromium screenshots; inspect them. When comparing real agent-produced commits, prepare isolated clean Git worktrees and run `rust-engineer compare LABEL PATH LABEL PATH` to evaluate identical acceptance checks; do not claim an automatically judged winner. A real external reviewer can be invoked with `rust-engineer review -- PROGRAM ARGS...` when available.

Report changed files, exact commit, tests and scope, evidence of real user flow, unresolved risks and blockers. Never mark the project complete on compilation alone. Use the quick gate during work and expensive checks on the final candidate; avoid unnecessary extra agents or repeated builds.
