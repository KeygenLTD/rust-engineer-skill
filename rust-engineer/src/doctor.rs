//! Yerel araç zinciri denetimi; hiçbir araç otomatik kurulmaz.
//! Bağımlılık: Rust standart kütüphanesi ve kontrol edilen gerçek komutlar.
use std::process::{Command, Stdio};

pub fn dispatch(args: &[String]) -> Result<(), String> {
    let release = match args {
        [] => false,
        [flag] if flag == "--release" => true,
        _ => return Err("usage: rust-engineer doctor [--release]".into()),
    };
    let mut checks: Vec<(&str, &[&str])> = vec![
        ("git", &["--version"]),
        ("cargo", &["--version"]),
        ("rustc", &["--version"]),
        ("cargo", &["fmt", "--version"]),
        ("cargo", &["clippy", "--version"]),
    ];
    if release {
        checks.extend([
            ("cargo", &["audit", "--version"][..]),
            ("cargo", &["deny", "--version"][..]),
            ("cargo", &["mutants", "--version"][..]),
            ("cargo", &["kani", "--version"][..]),
        ]);
    }
    let mut missing = 0;
    for (program, argv) in checks {
        let result = Command::new(program).args(argv).stdin(Stdio::null()).output();
        match result {
            Ok(out) if out.status.success() => {
                let version = String::from_utf8_lossy(&out.stdout);
                println!("OK {program} {argv:?} {}", version.trim());
            }
            Ok(out) => {
                missing += 1;
                println!("MISSING {program} {argv:?}: {}", out.status);
            }
            Err(error) => {
                missing += 1;
                println!("MISSING {program} {argv:?}: {error}");
            }
        }
    }
    if missing != 0 {
        return Err(format!("{missing} required tool checks failed"));
    }
    println!("Tool availability confirmed; project checks not executed.");
    Ok(())
}
