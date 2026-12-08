# Rust migration

The native binary is the migration target. Until parity is proven, the inherited Node CLI remains available; no missing command is silently simulated.

| Area | Native status |
|---|---|
| Cargo build and security gate | Implemented |
| Verification ledger status, cover, Rust gaps | Implemented; tests pending at commit |
| Ledger init, add, run, amend, sync, retire, waive, history | Implemented; CI pending |
| Explicit Rust mutation evidence and ledger integration | Implemented; automatic per-property mutation enumeration pending |
| Project initialization, config, decisions, run and finish | Not yet ported |
| Native install/uninstall of Rust skill | Implemented; full upstream suite installer pending |
| Reviewers, browser, reports, watchdog | Not yet ported |
| Cross-agent compatibility and removal of Node dependency | Not yet verified |

Native status reads the existing TSV format and hashes covered paths and bytes in the upstream order for ordinary Rust project paths. It deliberately rejects symlinks, empty covered sets, missing current run hashes and hand-written red evidence. This is stricter than upstream. A digest checks integrity, not authenticity: it is not a signature or proof of execution. Native gaps scans all tracked and unignored Rust files, not a branch diff. It excludes test directories and build output. Native ledger edits use an exclusive lock and refuse invalid paths; commands execute through the host shell and must be trusted. Execution timeouts, automatic mutation enumeration and complete upstream CLI flag parity are not implemented. Native verify is not yet wired into the release gate; do not treat the two as interchangeable.

Run from a project root:
```sh
rust-engineer verify status
rust-engineer verify cover src/lib.rs
rust-engineer verify gaps
```

Use `rust-engineer verify init` to initialize a ledger, then `rust-engineer verify add ID --kind invariant --property "A meaningful property" --covers src --command "cargo test" --level sampled` and `rust-engineer verify run ID`. The upstream CLI is needed for commands not yet ported. No release or package publication is implied by this migration.


Native mutation: `rust-engineer verify mutate ID --file src/lib.rs --find 'old expression' --replace 'new expression'`. It requires a passing current property, runs baseline and mutant in a copied Git file set, refuses surviving mutations and compilation-only failures, and never overwrites an existing evidence file. Commands run as trusted local code, not inside a security sandbox. Do not use commands with absolute paths or live credentials. Native install: `rust-engineer install --agent codex` (also agents, claude, cursor, grok, opencode, pi). `uninstall` removes only an exact matching skill file. This does not install the inherited 100x modes or verify that a real agent has loaded the skill.
