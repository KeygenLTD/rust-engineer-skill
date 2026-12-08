---
name: rust-engineer
description: Production-first Rust engineering with real tests, proof harnesses, security checks and explicit release evidence. Use for implementing, reviewing or shipping Rust projects without fake functionality.
license: MIT
---

# Rust Engineer Skill

Use the inherited 100x ledger and review process, with these stricter rules.
The native rust-engineer executable must be installed by the owner before use.

1. Read the repository rules, existing implementation, and the requested real user outcome. Map each acceptance criterion to a real check.
2. Write Rust by default. Preserve existing behavior and interfaces. Never substitute a mock backend, demo behavior or fake production data. Fixtures are allowed only in tests.
3. Build small, working slices. Write regression tests for failures and use Proptest for suitable properties in the target crate. Prefer real database/service integration tests in isolated staging environments.
4. Define safety and liveness properties. Add Kani harnesses exercising production functions; justify bounds, assumptions and coverage. Record each property, scope and command in the inherited 100x verification ledger. Do not describe sampling as exhaustive proof.
5. Run rust-engineer check in the workspace during development. Before release, run rust-engineer release with every required named Kani harness and real E2E integration test target. Review the cargo-mutants evidence and remaining coverage gaps. Do not run against production accounts or destructive live endpoints.
6. Independently review security, concurrency, errors, permissions and real user flows. Visual apps require real-device/browser evidence, not screenshots alone. A second reviewer is useful only if actually available.
7. Report the exact commit, command outcomes, proof scope and blockers. No production-ready claim on missing credentials, failed, skipped or stale checks. A passing CLI gate is not itself a production deployment or proof of full requirements.

Use the quick gate repeatedly and expensive release checks once on the candidate commit. Do not launch extra agents or repeated expensive runs without a reason.
