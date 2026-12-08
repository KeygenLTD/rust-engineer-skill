//! Gerçek Git deposu ve Cargo testi ile Rust defter yaşam döngüsü.
use std::{fs, path::PathBuf, process::{Command, Output}, time::{SystemTime, UNIX_EPOCH}};
struct Repo(PathBuf);
impl Drop for Repo { fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); } }
fn exec(root: &Repo, tool: &str, args: &[&str]) -> Output {
    Command::new(tool).args(args).current_dir(&root.0).output().unwrap()
}
fn ok(out: Output) {
    assert!(out.status.success(), "{} {}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
}
fn gate(root: &Repo, args: &[&str]) -> Output {
    exec(root, env!("CARGO_BIN_EXE_rust-engineer"), args)
}
#[test]
fn real_ledger_lifecycle() {
    let dir = std::env::temp_dir().join(format!("rust-ledger-{}-{}", std::process::id(), SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos()));
    fs::create_dir(&dir).unwrap();
    let repo = Repo(dir);
    fs::create_dir(repo.0.join("src")).unwrap();
    fs::write(repo.0.join("Cargo.toml"), "[package]\nname = \"ledger-fixture\"\nversion = \"0.1.0\"\nedition = \"2021\"\n").unwrap();
    fs::write(repo.0.join("src/lib.rs"), "pub fn sum(a: i32, b: i32) -> i32 { a + b }\n").unwrap();
    fs::create_dir(repo.0.join("tests")).unwrap();
    fs::write(repo.0.join("tests/sum.rs"), "#[test]\nfn correct() { assert_eq!(ledger_fixture::sum(2, 2), 4); }\n").unwrap();
    ok(exec(&repo,"git",&["init"]));
    ok(exec(&repo,"git",&["add","."]));
    ok(exec(&repo,"git",&["-c","user.name=Test","-c","user.email=test@example.invalid","commit","-m","fixture"]));
    ok(gate(&repo,&["verify","init"]));
    ok(gate(&repo,&["verify","add","sum","--kind","invariant","--property","Arithmetic test stays correct","--covers","src,tests","--command","cargo test --offline","--level","sampled"]));
    ok(gate(&repo,&["verify","run","sum"]));
    ok(gate(&repo,&["verify","add","empty","--kind","invariant","--property","Empty run must not be evidence","--covers","src","--command","cargo test --offline no_such_test","--level","sampled"]));
    assert!(!gate(&repo,&["verify","run","empty"]).status.success());
    ok(gate(&repo,&["verify","retire","empty","--why","Remove intentional negative test case"]));
    assert!(!gate(&repo,&["verify","status"]).status.success()); // no red proof
    ok(gate(&repo,&["verify","mutate","sum","--file","src/lib.rs","--find","a + b","--replace","a - b"]));
    ok(gate(&repo,&["verify","status"]));
    ok(gate(&repo,&["report"]));
    assert!(fs::read_to_string(repo.0.join("src/lib.rs")).unwrap().contains("a + b"));
    fs::write(repo.0.join("src/lib.rs"), "pub fn sum(a: i32, b: i32) -> i32 { a - b }\n").unwrap();
    assert!(!gate(&repo,&["report"]).status.success());
    assert!(!gate(&repo,&["verify","run","sum"]).status.success());
    assert!(!gate(&repo,&["verify","sync","sum","--note","reviewed failing code"]).status.success());
    ok(gate(&repo,&["verify","retire","sum","--why","The old property is no longer required"]));
    assert!(!gate(&repo,&["verify","status"]).status.success());
    ok(gate(&repo,&["verify","history","sum"]));
}

#[test]
fn native_installer_preserves_existing_files() {
    let dir = std::env::temp_dir().join(format!("rust-install-{}-{}",std::process::id(),SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos()));
    fs::create_dir(&dir).unwrap();
    let repo = Repo(dir);
    let home = repo.0.to_str().unwrap();
    ok(gate(&repo,&["install","--agent","codex","--home",home]));
    let skill = repo.0.join(".codex/skills/rust-engineer/SKILL.md");
    assert!(skill.is_file());
    ok(gate(&repo,&["install","--agent","codex","--home",home]));
    fs::write(&skill,"custom").unwrap();
    assert!(!gate(&repo,&["uninstall","--agent","codex","--home",home]).status.success());
    assert_eq!(fs::read_to_string(&skill).unwrap(),"custom");
    assert!(!gate(&repo,&["install","--agent","codex","--home",home]).status.success());
}

#[test]
fn additional_hosts_install_and_uninstall_exact_skill() {
    let dir = std::env::temp_dir().join(format!("rust-hosts-{}-{}", std::process::id(), SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos()));
    fs::create_dir(&dir).unwrap();
    let repo = Repo(dir);
    let home = repo.0.to_str().unwrap();
    let expected = include_str!("../skills/rust-engineer/SKILL.md");
    for (agent, path) in [
        ("deepseek", ".dsh/skills"),
        ("deepseek-tui", ".deepseek/skills"),
        ("hermes", ".hermes/skills"),
        ("antigravity", ".gemini/config/skills"),
        ("gemini", ".gemini/skills"),
        ("qwen", ".qwen/skills"),
        ("copilot", ".copilot/skills"),
        ("openclaw", ".openclaw/skills"),
        ("agents", ".agents/skills"),
        ("claude", ".claude/skills"),
        ("codex", ".codex/skills"),
        ("cursor", ".cursor/skills"),
        ("grok", ".grok/skills"),
        ("opencode", ".config/opencode/skills"),
        ("pi", ".pi/agent/skills"),
        ("deepseek-harness", ".dsh/skills"),
        ("dsh", ".dsh/skills"),
        ("hermes-agent", ".hermes/skills"),
        ("antigravity-cli", ".gemini/config/skills"),
        ("gemini-cli", ".gemini/skills"),
        ("qwen-code", ".qwen/skills"),
        ("github-copilot", ".copilot/skills"),
        ("kimi", ".agents/skills"),
        ("kimi-code-cli", ".agents/skills"),
        ("kimi-cli", ".agents/skills"),
        ("cline", ".agents/skills"),
        ("windsurf", ".codeium/windsurf/skills"),
        ("roo", ".roo/skills"),
        ("roo-code", ".roo/skills"),
        ("kilo", ".kilo/skills"),
        ("kilo-code", ".kilo/skills"),
        ("kiro", ".kiro/skills"),
        ("kiro-cli", ".kiro/skills"),
        ("junie", ".junie/skills"),
        ("amp", ".config/agents/skills"),
        ("replit", ".config/agents/skills"),
        ("zed", ".agents/skills"),
        ("warp", ".agents/skills"),
        ("continue", ".continue/skills"),
        ("goose", ".config/goose/skills"),
        ("openhands", ".openhands/skills"),
        ("droid", ".factory/skills"),
        ("factory", ".factory/skills"),
        ("devin", ".config/devin/skills"),
        ("trae", ".trae/skills"),
        ("augment", ".augment/skills"),
        ("minimax-code", ".minimax/skills"),
        ("minimax", ".minimax/skills"),
        ("mistral-vibe", ".vibe/skills"),
        ("vibe", ".vibe/skills"),
        ("qoder", ".qoder/skills"),
        ("crush", ".config/crush/skills"),
        ("tabnine-cli", ".tabnine/agent/skills"),
        ("tabnine", ".tabnine/agent/skills"),
        ("bob", ".bob/skills"),
        ("aider-desk", ".aider-desk/skills"),
        ("codebuddy", ".codebuddy/skills"),
        ("deepagents", ".deepagents/agent/skills"),
        ("rovodev", ".rovodev/skills"),
        ("iflow-cli", ".iflow/skills"),
        ("zencoder", ".zencoder/skills"),
        ("zenflow", ".zencoder/skills"),
        ("neovate", ".neovate/skills"),
        ("command-code", ".commandcode/skills"),
        ("codearts-agent", ".codeartsdoer/skills"),
        ("sarvam-code", ".agents/skills"),
    ] {
        ok(gate(&repo, &["install", "--agent", agent, "--home", home]));
        let file = repo.0.join(path).join("rust-engineer/SKILL.md");
        assert_eq!(fs::read_to_string(&file).unwrap(), expected);
        ok(gate(&repo, &["install", "--agent", agent, "--home", home]));
        ok(gate(&repo, &["uninstall", "--agent", agent, "--home", home]));
        assert!(!file.exists());
    }
    assert!(!gate(&repo, &["install", "--agent", "invalid-host", "--home", home]).status.success());
}
