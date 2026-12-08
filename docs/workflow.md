# Native workflow

These commands operate on a trusted Git repository. Local run state and logs are stored in the repository's Git directory under rust-engineer, so they do not contaminate the working tree. Run from the Git/Cargo workspace root. The current implementation supports one active brief per Git worktree; use another worktree for another run. Local state is not committed or synchronized.

```sh
rust-engineer project start "Implement authorization"
rust-engineer project require auth "Real authorization integration tests" -- cargo test --locked --test auth
rust-engineer log design "Use existing policy module" "Preserve interfaces"
rust-engineer project status
rust-engineer clock set 1800
rust-engineer review -- YOUR_REVIEWER_CLI ARGUMENTS
rust-engineer shots http://localhost:8080 chromium 390 844
rust-engineer project finish
```

Replace illustrative commands with actual tools and tests. The reviewer process is explicitly chosen by the user/agent; output is retained, not automatically declared independent or approving. Screenshots invoke an installed Chromium-compatible browser with a fresh temporary profile and check PNG dimensions, but do not verify page content or interactions. Do not use sensitive URLs or credentials. Browser availability and real reviewer-agent interaction require local verification.

The watchdog is foreground, stops at the configured deadline, and exits on a failed command:
```sh
rust-engineer clock set 3600
rust-engineer watchdog 60 -- YOUR_CHECK_COMMAND ARGUMENTS
```
It does not create an OS scheduled task or resume an external chat. Deadline and process limits use real time. On Unix cancellation attempts to kill the child process group; detached descendants may escape. On Windows only the direct child is killed. Commands are not sandboxed. Do not use untrusted commands.

Project finish checks Git cleanliness, current property evidence, all configured acceptance commands, the quick Cargo checks, and unchanged commit/ledger. It writes a local Markdown report only on success. It is not the full release gate or production certification. Requirements are immutable once registered; a new run requires a separate worktree or explicit manual archival of the local state. See migration scope for remaining upstream differences.
