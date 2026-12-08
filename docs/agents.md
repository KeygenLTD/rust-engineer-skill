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

## Additional native installation targets

These destinations follow the public [Agent Skills compatibility registry](https://github.com/vercel-labs/skills/blob/main/docs/agents.md). They use the same native installer; no external installer or Node.js is invoked. The registry documents default locations, not a guarantee of runtime interoperability. Agent-specific custom configuration may need manual setup (for example, Kiro custom agents may require a skills resource). Replit cloud environments require running installation in the appropriate local/remote environment.

| Agent | Install | Default destination |
|---|---|---|
| Kimi Code CLI | `rust-engineer install --agent kimi` | `~/.agents/skills/rust-engineer/SKILL.md` |
| Cline | `rust-engineer install --agent cline` | `~/.agents/skills/rust-engineer/SKILL.md` |
| Windsurf | `rust-engineer install --agent windsurf` | `~/.codeium/windsurf/skills/rust-engineer/SKILL.md` |
| Roo Code | `rust-engineer install --agent roo` | `~/.roo/skills/rust-engineer/SKILL.md` |
| Kilo Code | `rust-engineer install --agent kilo` | `~/.kilo/skills/rust-engineer/SKILL.md` |
| Kiro CLI | `rust-engineer install --agent kiro` | `~/.kiro/skills/rust-engineer/SKILL.md` |
| JetBrains Junie | `rust-engineer install --agent junie` | `~/.junie/skills/rust-engineer/SKILL.md` |
| Amp | `rust-engineer install --agent amp` | `~/.config/agents/skills/rust-engineer/SKILL.md` |
| Replit | `rust-engineer install --agent replit` | `~/.config/agents/skills/rust-engineer/SKILL.md` |
| Zed | `rust-engineer install --agent zed` | `~/.agents/skills/rust-engineer/SKILL.md` |
| Warp | `rust-engineer install --agent warp` | `~/.agents/skills/rust-engineer/SKILL.md` |
| Continue | `rust-engineer install --agent continue` | `~/.continue/skills/rust-engineer/SKILL.md` |
| Goose | `rust-engineer install --agent goose` | `~/.config/goose/skills/rust-engineer/SKILL.md` |
| OpenHands | `rust-engineer install --agent openhands` | `~/.openhands/skills/rust-engineer/SKILL.md` |
| Factory Droid | `rust-engineer install --agent droid` | `~/.factory/skills/rust-engineer/SKILL.md` |
| Devin for Terminal | `rust-engineer install --agent devin` | `~/.config/devin/skills/rust-engineer/SKILL.md` |
| Trae | `rust-engineer install --agent trae` | `~/.trae/skills/rust-engineer/SKILL.md` |
| Augment | `rust-engineer install --agent augment` | `~/.augment/skills/rust-engineer/SKILL.md` |
| MiniMax Code | `rust-engineer install --agent minimax-code` | `~/.minimax/skills/rust-engineer/SKILL.md` |
| Mistral Vibe | `rust-engineer install --agent mistral-vibe` | `~/.vibe/skills/rust-engineer/SKILL.md` |
| Qoder | `rust-engineer install --agent qoder` | `~/.qoder/skills/rust-engineer/SKILL.md` |
| Crush | `rust-engineer install --agent crush` | `~/.config/crush/skills/rust-engineer/SKILL.md` |
| Tabnine CLI | `rust-engineer install --agent tabnine-cli` | `~/.tabnine/agent/skills/rust-engineer/SKILL.md` |
| IBM Bob | `rust-engineer install --agent bob` | `~/.bob/skills/rust-engineer/SKILL.md` |
| AiderDesk | `rust-engineer install --agent aider-desk` | `~/.aider-desk/skills/rust-engineer/SKILL.md` |
| CodeBuddy | `rust-engineer install --agent codebuddy` | `~/.codebuddy/skills/rust-engineer/SKILL.md` |
| Deep Agents | `rust-engineer install --agent deepagents` | `~/.deepagents/agent/skills/rust-engineer/SKILL.md` |
| Rovo Dev | `rust-engineer install --agent rovodev` | `~/.rovodev/skills/rust-engineer/SKILL.md` |
| iFlow CLI | `rust-engineer install --agent iflow-cli` | `~/.iflow/skills/rust-engineer/SKILL.md` |
| Zencoder / Zenflow | `rust-engineer install --agent zencoder` | `~/.zencoder/skills/rust-engineer/SKILL.md` |
| Neovate | `rust-engineer install --agent neovate` | `~/.neovate/skills/rust-engineer/SKILL.md` |
| Command Code | `rust-engineer install --agent command-code` | `~/.commandcode/skills/rust-engineer/SKILL.md` |
| CodeArts Agent | `rust-engineer install --agent codearts-agent` | `~/.codeartsdoer/skills/rust-engineer/SKILL.md` |
| Sarvam Code | `rust-engineer install --agent sarvam-code` | `~/.agents/skills/rust-engineer/SKILL.md` |

Run `rust-engineer agents` to list all primary targets. Shared folders are intentionally shared by multiple agents; uninstalling a shared skill removes it for the other agents reading that folder too.
