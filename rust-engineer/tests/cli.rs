//! CLI'nin gerçek Cargo projesi üzerinde çalışmasını sınar.
//! Test verileri yalnızca geçici dizindedir; üretim kodu değildir.

use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

struct Fixture(PathBuf);
impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn fixture() -> Fixture {
    let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
    let root = env!("CARGO_BIN_EXE_rust-engineer");
    let dir = std::env::temp_dir().join(format!("engineer-test-{}-{now}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let f = Fixture(dir);
    fs::create_dir(f.0.join("src")).unwrap();
    fs::write(f.0.join("Cargo.toml"), "[package]\nname = \"gate-fixture\"\nversion = \"0.1.0\"\nedition = \"2021\"\n").unwrap();
    fs::write(f.0.join("src/lib.rs"), "pub fn add(a: i32, b: i32) -> i32 {\n    a + b\n}\n\n#[cfg(test)]\nmod tests {\n    #[test]\n    fn sums() {\n        assert_eq!(super::add(2, 3), 5);\n    }\n}\n").unwrap();
    assert!(Command::new("cargo").args(["generate-lockfile", "--offline"]).current_dir(&f.0).status().unwrap().success());
    assert!(!root.is_empty());
    f
}

fn gate(f: &Fixture) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_rust-engineer"))
        .arg("check")
        .current_dir(&f.0)
        .env_remove("CARGO_TARGET_DIR")
        .output()
        .unwrap()
}

#[test]
fn real_cargo_check_passes_then_blocks_defect() {
    let f = fixture();
    let good = gate(&f);
    assert!(good.status.success(), "{}\n{}", String::from_utf8_lossy(&good.stdout), String::from_utf8_lossy(&good.stderr));
    fs::write(f.0.join("src/lib.rs"), "pub fn add(a: i32, b: i32) -> i32 {\n    a - b\n}\n\n#[cfg(test)]\nmod tests {\n    #[test]\n    fn sums() {\n        assert_eq!(super::add(2, 3), 5);\n    }\n}\n").unwrap();
    let bad = gate(&f);
    assert!(!bad.status.success());
    assert!(String::from_utf8_lossy(&bad.stderr).contains("BLOCKED"));
}
