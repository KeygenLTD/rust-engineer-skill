# Native workflow

These commands operate on a trusted Git repository. Local run state and logs are stored in the repository's Git directory under rust-engineer, so they do not contaminate the working tree. Run from the Git/Cargo workspace root. One active brief is supported per worktree. Use `rust-engineer project archive` to move the entire local run to a timestamped sibling directory in Git metadata; then start another run. No project source or evidence is deleted. Local state is not committed or synchronized.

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

Project finish checks Git cleanliness, current property evidence, all configured acceptance commands, the quick Cargo checks, and unchanged commit/ledger. It writes a local Markdown report only on success. It is not the full release gate or production certification. Requirements are immutable once registered; archive the run before starting another one. See migration scope for remaining upstream differences.

## Candidate comparison and visual matrix

Use real, pre-existing clean worktrees of the same repository, containing candidate commits:

```sh
rust-engineer compare a ../candidate-a b ../candidate-b
rust-engineer matrix http://localhost:8080 chromium 390x844 800x600 1440x900
```

Comparison runs identical registered acceptance commands in each worktree and saves a report. It fails if any candidate fails or changes its commit/working tree. It does not create model outputs, choose a winner, or merge branches. The matrix captures actual screenshots for each size and saves a local Markdown gallery. It is not a DOM, interaction, or accessibility audit; visual inspection remains necessary.

## Reviewer panel and bounded repair

`rust-engineer panel -- PROGRAM ARGS... ::: PROGRAM ARGS...` runs 2–8 explicit reviewer commands sequentially against a clean commit. Each real stdout is saved; a failing/empty reviewer or modified candidate blocks the panel. The program does not judge reviewer independence or content.

`rust-engineer repair 3 -- PROGRAM ARGS...` runs registered acceptance checks, calls the chosen external editor/agent after failure, appends the absolute round-log directory as its last argument, and retests, up to the selected attempt limit (1–10). Start with a clean committed workspace; review uncommitted edits before committing. It never commits, pushes or deploys. The command is trusted local code, not sandboxed; only use a real agent adapter that understands the log-directory argument. The test fixture exercises actual process/edit/retest behavior, not a live AI provider.

Property runs, acceptance finish, repair and candidate comparison require a positive Cargo test summary or an explicit `PASS <assertion>` line from a trusted custom checker. A custom PASS marker is not proof by itself; inspect the checker and tests. Zero tests or empty output no longer suffice. Existing historical evidence from the previous engine must be regenerated with the native mutation command.
