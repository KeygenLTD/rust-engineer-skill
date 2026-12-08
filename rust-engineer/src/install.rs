//! Yerel ajan becerisi kurulumu ve güvenli kaldırma.
//! Bağımlılık: Rust std. Ağ erişimi ve Node.js gerekmez.
use std::{env,fs,io::Write,path::{Path,PathBuf}};
type Result<T> = std::result::Result<T,String>;
const SKILL: &str = include_str!("../../rust-skill/SKILL.md");

fn location(agent: &str) -> Result<&'static str> {
    match agent {
        "agents" => Ok(".agents/skills"),
        "claude" => Ok(".claude/skills"),
        "codex" => Ok(".codex/skills"),
        "cursor" => Ok(".cursor/skills"),
        "grok" => Ok(".grok/skills"),
        "opencode" => Ok(".config/opencode/skills"),
        "pi" => Ok(".pi/agent/skills"),
        "deepseek" | "deepseek-harness" | "dsh" => Ok(".dsh/skills"),
        "deepseek-tui" => Ok(".deepseek/skills"),
        "hermes" | "hermes-agent" => Ok(".hermes/skills"),
        "antigravity" | "antigravity-cli" => Ok(".gemini/config/skills"),
        "gemini" | "gemini-cli" => Ok(".gemini/skills"),
        "qwen" | "qwen-code" => Ok(".qwen/skills"),
        "copilot" | "github-copilot" => Ok(".copilot/skills"),
        "openclaw" => Ok(".openclaw/skills"),
        _ => Err("unknown agent: use agents, claude, codex, cursor, grok, opencode, pi, deepseek, deepseek-tui, hermes, antigravity, gemini, qwen, copilot or openclaw".into()),
    }
}
fn directory(home: &Path, rel: &str, create: bool) -> Result<PathBuf> {
    let mut p = home.canonicalize().map_err(|e| e.to_string())?;
    for part in rel.split('/').chain(["rust-engineer"]) {
        p.push(part);
        if create {
            match fs::create_dir(&p) {
                Ok(()) => (),
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => (),
                Err(e) => return Err(e.to_string()),
            }
        }
        let m = fs::symlink_metadata(&p).map_err(|e| e.to_string())?;
        if !m.is_dir() || m.file_type().is_symlink() { return Err(format!("unsafe install path {}",p.display())); }
    }
    Ok(p)
}
pub fn dispatch(args: &[String]) -> Result<()> {
    let mut agent = None;
    let mut home = None;
    let mut chunks = args[1..].chunks_exact(2);
    for p in &mut chunks {
        match p[0].as_str() {
            "--agent" if agent.is_none() => agent = Some(p[1].as_str()),
            "--home" if home.is_none() => home = Some(PathBuf::from(&p[1])),
            _ => return Err("invalid or duplicate install option".into()),
        }
    }
    if !chunks.remainder().is_empty() { return Err("missing option value".into()); }
    let rel = location(agent.ok_or("--agent required")?)?;
    let home = home.or_else(|| env::var_os(if cfg!(windows) {"USERPROFILE"} else {"HOME"}).map(PathBuf::from)).ok_or("home directory unavailable")?;
    let install = args[0] == "install";
    let folder = directory(&home,rel,install)?;
    let file = folder.join("SKILL.md");
    if install {
        match fs::OpenOptions::new().write(true).create_new(true).open(&file) {
            Ok(mut f) => { f.write_all(SKILL.as_bytes()).map_err(|e| e.to_string())?; f.sync_all().map_err(|e| e.to_string())?; }
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
                if !fs::symlink_metadata(&file).map_err(|e| e.to_string())?.file_type().is_file() || fs::read_to_string(&file).map_err(|e| e.to_string())? != SKILL { return Err("existing skill differs; left untouched".into()); }
            }
            Err(e) => return Err(e.to_string()),
        }
        println!("Installed {}",file.display());
    } else {
        if !fs::symlink_metadata(&file).map_err(|e| e.to_string())?.file_type().is_file() || fs::read_to_string(&file).map_err(|e| e.to_string())? != SKILL { return Err("existing skill differs; left untouched".into()); }
        fs::remove_file(&file).map_err(|e| e.to_string())?;
        println!("Removed {}",file.display());
    }
    Ok(())
}
