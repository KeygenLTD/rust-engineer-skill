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
    assert!(!gate(&r,&["review","--","git","not-a-real-command"]).status.success());
    assert!(!gate(&r,&["project","finish"]).status.success());
    ok(gate(&r,&["clock","clear"]));
    assert!(!gate(&r,&["watchdog","1","--","git","status"]).status.success());
    assert!(!gate(&r,&["shots","file:///tmp/private","chromium","800","600"]).status.success());
}
