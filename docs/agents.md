# Agent integration targets

The native Rust installer copies the embedded skill to the selected host's default user-level skill folder. This does not install the host or test its runtime. Restart or refresh the host and select rust-engineer. The documented paths assume default host configuration; custom configuration roots may differ. The --home argument sets the base home folder for installation tests or explicit home selection.

| Host | Installer target | Default path relative to home | Documentation |
|---|---|---|---|
| DeepSeek Harness (Desktop / CLI) | `deepseek` | `.dsh/skills/rust-engineer/SKILL.md` | [Upstream](https://github.com/deepseek-ai/deepseek-harness/blob/master/packages/skill/skill-filesystem/README.md) |
| DeepSeek-TUI | `deepseek-tui` | `.deepseek/skills/rust-engineer/SKILL.md` | [Upstream](https://github.com/zsept/DeepSeek-TUI) |
| Hermes Agent | `hermes` | `.hermes/skills/rust-engineer/SKILL.md` | [Upstream](https://hermes-agent.nousresearch.com/docs/user-guide/features/skills) |
| Google Antigravity | `antigravity` | `.gemini/config/skills/rust-engineer/SKILL.md` | [Upstream](https://antigravity.google/docs/skills/) |
| Gemini CLI | `gemini` | `.gemini/skills/rust-engineer/SKILL.md` | [Upstream](https://geminicli.com/docs/cli/skills/) |
| Qwen Code | `qwen` | `.qwen/skills/rust-engineer/SKILL.md` | [Upstream](https://qwenlm.github.io/qwen-code-docs/en/users/features/skills/) |
| GitHub Copilot CLI | `copilot` | `.copilot/skills/rust-engineer/SKILL.md` | [Upstream](https://docs.github.com/en/copilot/concepts/agents/about-agent-skills) |
| OpenClaw | `openclaw` | `.openclaw/skills/rust-engineer/SKILL.md` | [Upstream](https://docs.openclaw.ai/tools/skills) |

DeepSeek Harness is the official desktop and CLI agent from DeepSeek. Use `rust-engineer install --agent deepseek` (aliases: deepseek-harness, dsh). The default path is ~/.dsh/skills; if DSH_HOME has been customized, use that host's actual skill directory manually. DeepSeek-TUI is a separate terminal agent and is not the official desktop app. On both hosts use the skill discovery interface and select rust-engineer. The raw DeepSeek model API does not load local skill files.

File creation, repeat installation, removal and unknown host rejection are tested through the native executable. Live sessions on these newly added hosts have not been verified.
