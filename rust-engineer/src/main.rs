//! Gerçek Cargo, Git, Kani ve mutasyon kontrollerini çalıştıran doğrulama kapısı.
//! Bağımlılıklar: Rust std; harici araçlar kullanıcı tarafından kurulur.

mod ledger;
mod install;
mod workflow;
mod doctor;
mod evidence;

use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};
use std::time::{SystemTime, UNIX_EPOCH};

type Result<T> = std::result::Result<T, String>;

const HELP: &str = "rust-engineer verify init|add|run|sync|amend|retire|waive|history|mutate|status|cover|gaps\nrust-engineer agents\nrust-engineer doctor [--release]\nrust-engineer project start BRIEF | require ID DESCRIPTION -- PROGRAM ARGS... | status | finish | archive\nrust-engineer compare LABEL PATH LABEL PATH [LABEL PATH...]\nrust-engineer matrix URL BROWSER WIDTHxHEIGHT ...\nrust-engineer log PHASE DECISION REASON\nrust-engineer clock set SECONDS | status | clear\nrust-engineer review -- PROGRAM ARGS...\nrust-engineer panel -- PROGRAM ARGS... ::: PROGRAM ARGS...\nrust-engineer repair ATTEMPTS -- PROGRAM ARGS...\nrust-engineer watchdog INTERVAL_SECONDS -- PROGRAM ARGS...\nrust-engineer shots URL BROWSER WIDTH HEIGHT\nrust-engineer report\nrust-engineer install|uninstall --agent NAME [--home PATH]\nrust-engineer check\nrust-engineer release --harness NAME --e2e PACKAGE:TARGET\nRun from the target Cargo workspace. Repeat --harness and --e2e as needed.\ncheck: format, check, clippy, tests, doc tests.\nrelease: check + audit, deny, mutations, Kani and named integration tests.\nNo publishing, deployment or tool installation is performed.";

#[derive(Debug, PartialEq, Eq)]
enum Mode {
    Check,
    Release {
        harnesses: Vec<String>,
        e2e: Vec<(String, String)>,
    },
}

fn valid_name(value: &str) -> bool {
    !value.is_empty()
        && !value.starts_with('-')
        && value
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | ':'))
}

fn parse(args: &[String]) -> Result<Mode> {
    match args.first().map(String::as_str) {
        Some("check") if args.len() == 1 => Ok(Mode::Check),
        Some("release") => {
            let mut harnesses = Vec::new();
            let mut e2e = Vec::new();
            let mut items = args[1..].chunks_exact(2);
            for pair in &mut items {
                let value = &pair[1];
                if !valid_name(value) {
                    return Err(format!("invalid value: {value}"));
                }
                match pair[0].as_str() {
                    "--harness" => harnesses.push(value.clone()),
                    "--e2e" => {
                        let (pkg, target) = value
                            .split_once(':')
                            .ok_or("E2E must be PACKAGE:TARGET")?;
                        if !valid_name(pkg) || !valid_name(target) || target.contains(':') {
                            return Err("invalid E2E package or target".into());
                        }
                        e2e.push((pkg.to_owned(), target.to_owned()));
                    }
                    other => return Err(format!("unknown option: {other}")),
                }
            }
            if !items.remainder().is_empty() || harnesses.is_empty() || e2e.is_empty() {
                return Err("release requires at least one --harness and one --e2e".into());
            }
            Ok(Mode::Release { harnesses, e2e })
        }
        _ => Err(HELP.into()),
    }
}

fn command(root: &Path, tool: &str, args: &[&str]) -> Command {
    let mut cmd = Command::new(tool);
    cmd.current_dir(root)
        .args(args)
        .env("CARGO_TERM_COLOR", "never");
    cmd
}

fn run(root: &Path, tool: &str, args: &[&str]) -> Result<()> {
    println!("RUN {tool} {args:?}");
    let status = command(root, tool, args)
        .status()
        .map_err(|e| format!("{tool} unavailable: {e}"))?;
    if !status.success() {
        return Err(format!("{tool} {args:?}: {status}"));
    }
    println!("PASS {tool} {args:?}");
    Ok(())
}

fn capture(root: &Path, tool: &str, args: &[&str]) -> Result<String> {
    let out = command(root, tool, args)
        .output()
        .map_err(|e| format!("{tool} unavailable: {e}"))?;
    if !out.status.success() {
        return Err(format!(
            "{tool} {args:?}: {}\n{}",
            out.status,
            String::from_utf8_lossy(&out.stderr)
        ));
    }
    String::from_utf8(out.stdout).map_err(|e| e.to_string())
}

fn check(root: &Path) -> Result<()> {
    for args in [
        vec!["fmt", "--all", "--", "--check"],
        vec!["check", "--locked", "--workspace", "--all-targets", "--all-features"],
        vec!["clippy", "--locked", "--workspace", "--all-targets", "--all-features", "--", "-D", "warnings"],
        vec!["test", "--locked", "--workspace", "--all-targets", "--all-features"],
        vec!["test", "--locked", "--workspace", "--doc", "--all-features"],
    ] {
        run(root, "cargo", &args)?;
    }
    Ok(())
}

fn git_head(root: &Path) -> Result<String> {
    if !capture(root, "git", &["status", "--porcelain", "--untracked-files=all"])?
        .trim()
        .is_empty()
    {
        return Err("release requires a clean Git worktree".into());
    }
    Ok(capture(root, "git", &["rev-parse", "HEAD"])?.trim().to_owned())
}

fn output_dir() -> Result<PathBuf> {
    let time = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|e| e.to_string())?
        .as_nanos();
    let path = env::temp_dir().join(format!("rust-engineer-{}-{time}", std::process::id()));
    fs::create_dir(&path).map_err(|e| e.to_string())?;
    Ok(path)
}

fn mutations(root: &Path) -> Result<()> {
    let path = output_dir()?;
    println!("Mutation evidence: {}", path.display());
    let path_str = path.to_str().ok_or("non-UTF-8 mutation output path")?;
    run(root, "cargo", &["mutants", "--all-features", "--output", path_str])?;
    let caught = fs::read_to_string(path.join("mutants.out/caught.txt"))
        .map_err(|e| format!("no mutation evidence: {e}"))?;
    if caught.trim().is_empty() {
        return Err("no caught mutations; test sensitivity is unproven".into());
    }
    Ok(())
}

fn positive_tests(output: &str) -> bool {
    output.lines().any(|line| {
        line.strip_prefix("test result: ok. ")
            .and_then(|s| s.split_once(" passed"))
            .and_then(|(n, _)| n.parse::<usize>().ok())
            .is_some_and(|n| n > 0)
    })
}

fn e2e_test(root: &Path, package: &str, target: &str) -> Result<()> {
    let args = ["test", "--locked", "--all-features", "-p", package, "--test", target];
    println!("RUN cargo {args:?}");
    let out = command(root, "cargo", &args)
        .output()
        .map_err(|e| e.to_string())?;
    let stdout = String::from_utf8_lossy(&out.stdout);
    print!("{stdout}");
    eprint!("{}", String::from_utf8_lossy(&out.stderr));
    if !out.status.success() || !positive_tests(&stdout) {
        return Err(format!("E2E {package}:{target} failed or ran zero passing tests"));
    }
    Ok(())
}

fn execute(root: &Path, mode: Mode) -> Result<()> {
    if !root.join("Cargo.toml").is_file() || !root.join("Cargo.lock").is_file() {
        return Err("run at a Cargo workspace with a committed Cargo.lock".into());
    }
    match mode {
        Mode::Check => {
            check(root)?;
            println!("CHECK PASSED (not release or production verification)");
        }
        Mode::Release { harnesses, e2e } => {
            let head = git_head(root)?;
            println!("Verifying commit {head}");
            ledger::release_gate(root)?;
            check(root)?;
            run(root, "cargo", &["audit", "--deny", "warnings"])?;
            run(root, "cargo", &["deny", "check"])?;
            for harness in harnesses {
                run(root, "cargo", &["kani", "--workspace", "--all-features", "--harness", &harness])?;
            }
            mutations(root)?;
            for (pkg, target) in e2e {
                e2e_test(root, &pkg, &target)?;
            }
            if git_head(root)? != head {
                return Err("HEAD changed during verification".into());
            }
            ledger::release_gate(root)?;
            println!("RELEASE CHECKS PASSED for {head}; no deployment or independent production verification");
        }
    }
    Ok(())
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    if matches!(args.as_slice(), [arg] if arg == "--help" || arg == "-h") {
        println!("{HELP}");
        return ExitCode::SUCCESS;
    }
    if args.first().is_some_and(|arg| arg == "doctor") {
        return match doctor::dispatch(&args[1..]) {
            Ok(()) => ExitCode::SUCCESS,
            Err(error) => { eprintln!("BLOCKED: {error}"); ExitCode::FAILURE }
        };
    }
    if matches!(args.first().map(String::as_str), Some("project" | "log" | "clock" | "review" | "watchdog" | "shots" | "compare" | "matrix" | "panel" | "repair")) {
        return match env::current_dir().map_err(|e| e.to_string()).and_then(|root| workflow::dispatch(&root, &args)) {
            Ok(()) => ExitCode::SUCCESS,
            Err(error) => { eprintln!("BLOCKED: {error}"); ExitCode::FAILURE }
        };
    }
    if args.len() == 1 && args[0] == "report" {
        return match env::current_dir().map_err(|e| e.to_string()).and_then(|root| ledger::report(&root)) {
            Ok(()) => ExitCode::SUCCESS,
            Err(error) => { eprintln!("BLOCKED: {error}"); ExitCode::FAILURE }
        };
    }
    if args.len() == 1 && args[0] == "agents" {
        return match install::list() {
            Ok(()) => ExitCode::SUCCESS,
            Err(error) => { eprintln!("BLOCKED: {error}"); ExitCode::FAILURE }
        };
    }
    if matches!(args.first().map(String::as_str), Some("install" | "uninstall")) {
        return match install::dispatch(&args) {
            Ok(()) => ExitCode::SUCCESS,
            Err(error) => { eprintln!("BLOCKED: {error}"); ExitCode::FAILURE }
        };
    }
    if args.first().is_some_and(|arg| arg == "verify") {
        return match env::current_dir().map_err(|e| e.to_string()).and_then(|root| ledger::dispatch(&root, &args[1..])) {
            Ok(()) => ExitCode::SUCCESS,
            Err(error) => { eprintln!("BLOCKED: {error}"); ExitCode::FAILURE }
        };
    }
    let result = parse(&args).and_then(|mode| {
        let root = env::current_dir().map_err(|e| e.to_string())?;
        execute(&root, mode)
    });
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("BLOCKED: {error}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(values: &[&str]) -> Vec<String> {
        values.iter().map(|s| (*s).to_owned()).collect()
    }

    #[test]
    fn release_requires_evidence_targets() {
        assert!(parse(&args(&["release"])).is_err());
        assert!(parse(&args(&["release", "--harness", "proof"])).is_err());
        assert!(parse(&args(&["release", "--e2e", "pkg:e2e"])).is_err());
    }

    #[test]
    fn rejects_unknown_flags_and_injection() {
        assert!(parse(&args(&["check", "--skip"])).is_err());
        assert!(parse(&args(&["release", "--harness", "--help", "--e2e", "a:b"])).is_err());
        assert!(parse(&args(&["release", "--harness", "proof;echo", "--e2e", "a:b"])).is_err());
    }

    #[test]
    fn accepts_named_proofs_and_e2e() {
        assert_eq!(
            parse(&args(&["release", "--harness", "rules::proof", "--e2e", "app:real_e2e"])),
            Ok(Mode::Release {
                harnesses: vec!["rules::proof".into()],
                e2e: vec![("app".into(), "real_e2e".into())],
            })
        );
    }

    #[test]
    fn zero_tests_do_not_count() {
        assert!(!positive_tests("test result: ok. 0 passed; 0 failed; 1 ignored"));
        assert!(positive_tests("test result: ok. 2 passed; 0 failed; 0 ignored"));
        assert!(!positive_tests("test result: FAILED. 2 passed; 1 failed"));
    }
}
