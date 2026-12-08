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
    fs::write(repo.0.join("src/lib.rs"), "#[test]\nfn correct() { assert_eq!(2 + 2, 4); }\n").unwrap();
    ok(exec(&repo,"git",&["init"]));
    ok(exec(&repo,"git",&["add","."]));
    ok(exec(&repo,"git",&["-c","user.name=Test","-c","user.email=test@example.invalid","commit","-m","fixture"]));
    ok(gate(&repo,&["verify","init"]));
    ok(gate(&repo,&["verify","add","sum","--kind","invariant","--property","Arithmetic test stays correct","--covers","src","--command","cargo test --offline","--level","sampled"]));
    ok(gate(&repo,&["verify","run","sum"]));
    assert!(!gate(&repo,&["verify","status"]).status.success()); // no red proof
    ok(gate(&repo,&["verify","mutate","sum","--file","src/lib.rs","--find","2 + 2","--replace","2 + 3"]));
    ok(gate(&repo,&["verify","status"]));
    assert!(fs::read_to_string(repo.0.join("src/lib.rs")).unwrap().contains("2 + 2"));
    fs::write(repo.0.join("src/lib.rs"), "#[test]\nfn correct() { assert_eq!(2 + 2, 5); }\n").unwrap();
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
