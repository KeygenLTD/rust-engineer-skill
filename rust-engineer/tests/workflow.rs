//! CLI gerçek süreçleri, yerel proje durumunu ve kabul testi kaydını sınar.
use std::{fs,path::PathBuf,process::{Command,Output},time::{SystemTime,UNIX_EPOCH}};
struct Repo(PathBuf);
impl Drop for Repo { fn drop(&mut self){let _=fs::remove_dir_all(&self.0);} }
fn exec(r:&Repo,tool:&str,args:&[&str])->Output{Command::new(tool).args(args).current_dir(&r.0).output().unwrap()}
fn gate(r:&Repo,args:&[&str])->Output{exec(r,env!("CARGO_BIN_EXE_rust-engineer"),args)}
fn ok(o:Output){assert!(o.status.success(),"{} {}",String::from_utf8_lossy(&o.stdout),String::from_utf8_lossy(&o.stderr));}
#[test]
fn workflow_runs_real_commands_and_preserves_requirements(){
    let path=std::env::temp_dir().join(format!("rust-workflow-{}-{}",std::process::id(),SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos()));
    fs::create_dir(&path).unwrap();
    let r=Repo(path);
    ok(exec(&r,"git",&["init"]));
    fs::write(r.0.join("Cargo.toml"),"[package]\nname = \"workflow-test\"\nversion = \"0.1.0\"\nedition = \"2021\"\n").unwrap();
    fs::create_dir(r.0.join("src")).unwrap();
    fs::write(r.0.join("src/lib.rs"),"pub fn one() -> u32 { 1 }\n").unwrap();
    ok(exec(&r,"git",&["add","."]));
    ok(exec(&r,"git",&["-c","user.name=Test","-c","user.email=test@example.invalid","commit","-m","fixture"]));
    ok(gate(&r,&["project","start","Build actual software"]));
    assert!(!gate(&r,&["project","start","Overwrite"]).status.success());
    ok(gate(&r,&["project","require","compile","Check workspace","--","cargo","check","--offline"]));
    assert!(!gate(&r,&["project","require","compile","Duplicate","--","cargo","check"]).status.success());
    let out=gate(&r,&["project","status"]);
    assert!(String::from_utf8_lossy(&out.stdout).contains("compile: Check workspace"));
    ok(out);
    ok(gate(&r,&["log","build","Use Cargo","Native verification"]));
    ok(gate(&r,&["clock","set","60"]));
    ok(gate(&r,&["clock","status"]));
    ok(gate(&r,&["review","--","git","log","-1","--oneline"]));
    ok(gate(&r,&["panel","--","git","log","-1","--oneline",":::","git","show","--stat","HEAD"]));
    assert!(!gate(&r,&["panel","--","git","log","-1","--oneline",":::","git","not-a-real-command"]).status.success());
    assert!(!gate(&r,&["review","--","git","not-a-real-command"]).status.success());
    assert!(!gate(&r,&["project","finish"]).status.success());
    ok(gate(&r,&["clock","clear"]));
    assert!(!gate(&r,&["watchdog","1","--","git","status"]).status.success());
    assert!(!gate(&r,&["shots","file:///tmp/private","chromium","800","600"]).status.success());
    ok(gate(&r,&["project","archive"]));
    assert!(!gate(&r,&["project","status"]).status.success());
    ok(gate(&r,&["project","start","Next real project"]));
    assert!(fs::read_dir(r.0.join(".git")).unwrap().filter_map(|e|e.ok()).any(|e|e.file_name().to_string_lossy().starts_with("rust-engineer-archive-")));
}

#[test]
fn real_finish_requires_and_records_passing_acceptance() {
    let path = std::env::temp_dir().join(format!("rust-finish-{}-{}", std::process::id(), SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos()));
    fs::create_dir(&path).unwrap();
    let r = Repo(path);
    ok(exec(&r, "git", &["init"]));
    fs::write(r.0.join(".gitignore"), "/target/\n").unwrap();
    fs::write(r.0.join("Cargo.toml"), "[package]\nname = \"finish-fixture\"\nversion = \"0.1.0\"\nedition = \"2021\"\n").unwrap();
    fs::create_dir(r.0.join("src")).unwrap();
    fs::create_dir(r.0.join("tests")).unwrap();
    fs::write(r.0.join("src/lib.rs"), "pub fn add(a: i32, b: i32) -> i32 {\n    a + b\n}\n").unwrap();
    fs::write(r.0.join("tests/acceptance.rs"), "#[test]\nfn adds() {\n    assert_eq!(finish_fixture::add(2, 3), 5);\n}\n").unwrap();
    ok(exec(&r, "cargo", &["generate-lockfile", "--offline"]));
    ok(exec(&r, "git", &["add", "."]));
    ok(exec(&r, "git", &["-c", "user.name=Test", "-c", "user.email=test@example.invalid", "commit", "-m", "fixture"]));
    ok(gate(&r, &["doctor"]));
    ok(gate(&r, &["project", "start", "Implement verified addition"]));
    ok(gate(&r, &["project", "require", "addition", "Addition integration assertion", "--", "cargo", "test", "--locked", "--offline", "--test", "acceptance"]));
    ok(gate(&r, &["verify", "init"]));
    ok(gate(&r, &["verify", "add", "addition", "--kind", "invariant", "--property", "Addition returns the correct sum", "--covers", "src,tests,Cargo.toml,Cargo.lock", "--command", "cargo test --locked --offline --test acceptance", "--level", "sampled"]));
    ok(gate(&r, &["verify", "run", "addition"]));
    ok(gate(&r, &["verify", "mutate", "addition", "--file", "src/lib.rs", "--find", "a + b", "--replace", "a - b"]));
    ok(exec(&r, "git", &["add", "verify"]));
    ok(exec(&r, "git", &["-c", "user.name=Test", "-c", "user.email=test@example.invalid", "commit", "-m", "evidence"]));
    let out = gate(&r, &["project", "finish"]);
    assert!(String::from_utf8_lossy(&out.stdout).contains("PASS addition"));
    ok(out);
    let state = r.0.join(".git/rust-engineer");
    let reports: Vec<_> = fs::read_dir(&state).unwrap().filter_map(|e| e.ok()).filter(|e| e.file_name().to_string_lossy().starts_with("finish-")).collect();
    assert_eq!(reports.len(), 1);
    assert!(fs::read_to_string(reports[0].path()).unwrap().contains("PASS addition"));
    fs::write(r.0.join("src/lib.rs"), "pub fn add(a: i32, b: i32) -> i32 {\n    a - b\n}\n").unwrap();
    assert!(!gate(&r, &["project", "finish"]).status.success());
    assert_eq!(fs::read_dir(&state).unwrap().filter_map(|e| e.ok()).filter(|e| e.file_name().to_string_lossy().starts_with("finish-")).count(), 1);
}

#[test]
fn compares_real_git_worktrees_without_modifying_primary() {
    let path=std::env::temp_dir().join(format!("rust-compare-{}-{}",std::process::id(),SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos()));
    fs::create_dir(&path).unwrap();
    let outer=Repo(path);
    let primary=outer.0.join("primary");
    fs::create_dir(&primary).unwrap();
    let r=Repo(primary);
    ok(exec(&r,"git",&["init"]));
    fs::write(r.0.join("Cargo.toml"),"[package]\nname = \"comparison-fixture\"\nversion = \"0.1.0\"\nedition = \"2021\"\n").unwrap();
    fs::create_dir(r.0.join("src")).unwrap();
    fs::write(r.0.join("src/lib.rs"),"#[test]\nfn value() { assert_eq!(2+2, 4); }\n").unwrap();
    fs::write(r.0.join(".gitignore"),"/target/\n").unwrap();
    ok(exec(&r,"cargo",&["generate-lockfile","--offline"]));
    ok(exec(&r,"git",&["add","."]));
    ok(exec(&r,"git",&["-c","user.name=Test","-c","user.email=test@example.invalid","commit","-m","baseline"]));
    let good=outer.0.join("good");
    let bad=outer.0.join("bad");
    ok(exec(&r,"git",&["worktree","add","--detach",good.to_str().unwrap(),"HEAD"]));
    ok(exec(&r,"git",&["worktree","add","--detach",bad.to_str().unwrap(),"HEAD"]));
    let bad_repo=Repo(bad.clone());
    fs::write(bad.join("src/lib.rs"),"#[test]\nfn value() { assert_eq!(2+2, 5); }\n").unwrap();
    ok(exec(&bad_repo,"git",&["add","."]));
    ok(exec(&bad_repo,"git",&["-c","user.name=Test","-c","user.email=test@example.invalid","commit","-m","defect"]));
    ok(gate(&r,&["project","start","Compare actual candidates"]));
    ok(gate(&r,&["project","require","value","Value remains correct","--","cargo","test","--locked","--offline"]));
    let out=gate(&r,&["compare","good",good.to_str().unwrap(),"bad",bad.to_str().unwrap()]);
    assert!(!out.status.success());
    let output=String::from_utf8_lossy(&out.stdout);
    assert!(output.contains("PASS value")&&output.contains("FAIL value"),"{output}");
    assert!(fs::read_to_string(r.0.join("src/lib.rs")).unwrap().contains("2+2, 4"));
    assert!(!gate(&r,&["compare","one",good.to_str().unwrap(),"two",good.to_str().unwrap()]).status.success());
}

#[cfg(unix)]
#[test]
fn repair_runs_real_external_command_and_retests() {
    let path = std::env::temp_dir().join(format!("rust-repair-{}-{}", std::process::id(), SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos()));
    fs::create_dir(&path).unwrap();
    let r = Repo(path);
    ok(exec(&r,"git",&["init"]));
    fs::write(r.0.join(".gitignore"),"/target/\n").unwrap();
    fs::write(r.0.join("Cargo.toml"),"[package]\nname = \"repair-fixture\"\nversion = \"0.1.0\"\nedition = \"2021\"\n").unwrap();
    fs::create_dir(r.0.join("src")).unwrap();
    fs::write(r.0.join("src/lib.rs"),"pub fn add(a: i32, b: i32) -> i32 {\n    a - b\n}\n\n#[cfg(test)]\nmod tests {\n    #[test]\n    fn adds() {\n        assert_eq!(super::add(2, 3), 5);\n    }\n}\n").unwrap();
    ok(exec(&r,"cargo",&["generate-lockfile","--offline"]));
    ok(exec(&r,"git",&["add","."]));
    ok(exec(&r,"git",&["-c","user.name=Test","-c","user.email=test@example.invalid","commit","-m","defect"]));
    ok(gate(&r,&["project","start","Repair actual defective function"]));
    ok(gate(&r,&["project","require","add","Addition assertion","--","cargo","test","--locked","--offline"]));
    // Test-only deterministic external editor; production repair uses the operator's real agent.
    let out=gate(&r,&["repair","1","--","sh","-c","test -d \"$1\" && sed -i.bak 's/a - b/a + b/' src/lib.rs && rm src/lib.rs.bak","repair-fixture"]);
    ok(out);
    assert!(fs::read_to_string(r.0.join("src/lib.rs")).unwrap().contains("a + b"));
    assert!(!gate(&r,&["project","finish"]).status.success()); // no commit or ledger evidence
}
