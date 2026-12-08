# Rust migration

The native binary is the migration target. Until parity is proven, the inherited Node CLI remains available; no missing command is silently simulated.

| Area | Native status |
|---|---|
| Cargo build and security gate | Implemented |
| Verification ledger status, cover, Rust gaps | Implemented; tests pending at commit |
| Ledger create, run, amend, sync, retire, history | Not yet ported |
| Mutation evidence generation and ledger integration | Not yet ported |
| Project initialization, config, decisions, run and finish | Not yet ported |
| Agent installer, reviewers, browser, reports, watchdog | Not yet ported |
| Cross-agent compatibility and removal of Node dependency | Not yet verified |

Native status reads the existing TSV format and hashes covered paths and bytes in the upstream order for ordinary Rust project paths. It deliberately rejects symlinks, empty covered sets, missing current run hashes and hand-written red evidence. This is stricter than upstream. A digest checks integrity, not authenticity: it is not a signature or proof of execution. Native gaps scans all tracked and unignored Rust files, not a branch diff. It excludes test directories and build output. Native verify is not yet wired into the release gate; do not treat the two as interchangeable.

Run from a project root:
```sh
rust-engineer verify status
rust-engineer verify cover src/lib.rs
rust-engineer verify gaps
```

The upstream CLI is needed for commands not yet ported. No release or package publication is implied by this migration.
