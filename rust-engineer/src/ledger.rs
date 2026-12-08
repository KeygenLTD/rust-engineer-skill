//! 100x doğrulama defterinin Rust okuma ve denetim katmanı.
//! Bağımlılıklar: standart kütüphane, Git ve yerel SHA-256 uygulaması.
//! Mevcut TSV biçimini korur; şüpheli veya eksik kanıtta hata verir.

mod sha256;
mod edit;
mod mutation;

use std::collections::BTreeSet;
use std::fs;
use std::path::{Component, Path, PathBuf};
use std::process::Command;

type Result<T> = std::result::Result<T, String>;

const HEADER: &str = "id\tkind\tproperty\tcovers\tcovers_hash\tcommand\tlevel\tred\tstatus\tchecked_at\tcommit\tran_hash";
const KINDS: &[&str] = &["state", "transition", "precondition", "postcondition", "invariant", "liveness", "waived"];
const LEVELS: &[&str] = &["exhaustive", "bounded", "sampled"];

#[derive(Debug)]
struct Row {
    fields: Vec<String>,
}
impl Row {
    fn field(&self, i: usize) -> &str {
        &self.fields[i]
    }
    fn covers(&self) -> impl Iterator<Item = &str> {
        self.field(3).split(',').map(str::trim).filter(|s| !s.is_empty())
    }
    fn covers_file(&self, file: &str) -> bool {
        self.covers().any(|entry| file == entry || file.strip_prefix(entry).is_some_and(|s| s.starts_with('/')))
    }
}

fn safe_rel(value: &str) -> bool {
    !value.is_empty() && !value.contains(['\\', ':', '\0']) && Path::new(value).components().all(|c| matches!(c, Component::Normal(_))) && !value.split('/').any(|part| part.is_empty() || part == "." || part == "..")
}

fn read_rows(root: &Path) -> Result<Vec<Row>> {
    let data = fs::read_to_string(checked_path(root, "verify/ledger.tsv")?).map_err(|e| format!("ledger unavailable: {e}"))?;
    let mut lines = data.lines();
    if lines.next() != Some(HEADER) {
        return Err("invalid ledger header".into());
    }
    let mut ids = BTreeSet::new();
    let mut rows = Vec::new();
    for line in lines.filter(|line| !line.is_empty()) {
        let fields: Vec<_> = line.split('\t').map(str::to_owned).collect();
        if fields.len() != 12 {
            return Err("invalid ledger row: expected 12 columns".into());
        }
        let row = Row { fields };
        let id = row.field(0);
        if id.is_empty() || !id.as_bytes()[0].is_ascii_lowercase() && !id.as_bytes()[0].is_ascii_digit() || !id.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-') || !ids.insert(id.to_owned()) {
            return Err(format!("invalid or duplicate property id: {id}"));
        }
        if !KINDS.contains(&row.field(1)) || row.field(2).trim().chars().count() < 12 || row.covers().count() == 0 || !row.covers().all(safe_rel) {
            return Err(format!("invalid property: {id}"));
        }
        if row.field(1) != "waived" && (!LEVELS.contains(&row.field(6)) || row.field(5).trim().is_empty()) {
            return Err(format!("invalid verification level or command: {id}"));
        }
        rows.push(row);
    }
    Ok(rows)
}

fn checked_path(root: &Path, rel: &str) -> Result<PathBuf> {
    if !safe_rel(rel) {
        return Err(format!("unsafe path: {rel}"));
    }
    let mut path = root.to_path_buf();
    for part in rel.split('/') {
        path.push(part);
        let metadata = fs::symlink_metadata(&path).map_err(|e| format!("{rel}: {e}"))?;
        if metadata.file_type().is_symlink() {
            return Err(format!("symbolic link not accepted: {rel}"));
        }
    }
    Ok(path)
}

fn walk(root: &Path, rel: &str, files: &mut BTreeSet<String>) -> Result<()> {
    let path = checked_path(root, rel)?;
    if path.is_file() {
        files.insert(rel.to_owned());
    } else if path.is_dir() {
        for entry in fs::read_dir(path).map_err(|e| e.to_string())? {
            let entry = entry.map_err(|e| e.to_string())?;
            let name = entry.file_name().into_string().map_err(|_| "non-UTF-8 filename")?;
            if name.starts_with('.') || ["node_modules", "dist", "build", "coverage", "vendor", "target"].contains(&name.as_str()) {
                continue;
            }
            walk(root, &format!("{rel}/{name}"), files)?;
        }
    } else {
        return Err(format!("not a regular file or directory: {rel}"));
    }
    Ok(())
}

fn hash_covers(root: &Path, row: &Row) -> Result<String> {
    let mut files = BTreeSet::new();
    for entry in row.covers() {
        walk(root, entry, &mut files)?;
    }
    if files.is_empty() {
        return Err("no covered files".into());
    }
    let mut hash = sha256::Sha256::new();
    for file in files {
        hash.update(file.as_bytes());
        hash.update(&[0]);
        let mut reader = fs::File::open(checked_path(root, &file)?).map_err(|e| e.to_string())?;
        let mut buf = [0; 8192];
        use std::io::Read;
        loop {
            let n = reader.read(&mut buf).map_err(|e| e.to_string())?;
            if n == 0 { break; }
            hash.update(&buf[..n]);
        }
        hash.update(&[0]);
    }
    Ok(hash.hex()[..16].to_owned())
}

fn red_evidence(root: &Path, row: &Row) -> Result<()> {
    let expected = format!("verify/red/{}.txt", row.field(0));
    if row.field(7) != expected {
        return Err("unexpected red evidence path".into());
    }
    let raw = fs::read_to_string(checked_path(root, &expected)?).map_err(|e| e.to_string())?.replace("\r\n", "\n");
    let parts: Vec<_> = raw.splitn(6, '\n').collect();
    if parts.len() != 6 || !["# made by 100x verify mutate", "# made by rust-engineer verify mutate"].contains(&parts[0]) {
        return Err("unverified or hand-written failing evidence".into());
    }
    let normalized = row.field(5).split_whitespace().collect::<Vec<_>>().join(" ");
    if parts[1] != format!("# command: {normalized}") || !parts[2].strip_prefix("# defect: ").is_some_and(|s| !s.is_empty()) || !parts[3].strip_prefix("# exit: ").is_some_and(|s| !s.is_empty()) {
        return Err("red evidence command or metadata mismatch".into());
    }
    if parts[0] == "# made by rust-engineer verify mutate" && !parts[2].starts_with(&format!("# defect: hash={} ", row.field(4))) {
        return Err("mutation evidence covers another revision".into());
    }
    let mut hash = sha256::Sha256::new();
    hash.update(parts[5].as_bytes());
    if parts[4] != format!("# digest: {}", &hash.hex()[..16]) {
        return Err("red evidence digest mismatch".into());
    }
    if !parts[5].lines().any(|line| line.strip_prefix("FAIL").is_some_and(|rest| rest.starts_with(char::is_whitespace) && !rest.trim().is_empty())) {
        return Err("red evidence has no FAIL line".into());
    }
    Ok(())
}

fn state(root: &Path, row: &Row) -> Result<&'static str> {
    let hash = hash_covers(root, row)?;
    if hash != row.field(4) {
        return Err("stale covered code".into());
    }
    if row.field(1) == "waived" {
        return Ok("waived");
    }
    if row.field(8) != "holds" || row.field(11) != hash || row.field(9).is_empty() || row.field(10).is_empty() {
        return Err("missing or stale passing run".into());
    }
    red_evidence(root, row)?;
    Ok("holds")
}

fn git_files(root: &Path) -> Result<Vec<String>> {
    let out = Command::new("git").args(["ls-files", "-z", "--cached", "--others", "--exclude-standard"]).current_dir(root).output().map_err(|e| e.to_string())?;
    if !out.status.success() {
        return Err("git ls-files failed".into());
    }
    let output = String::from_utf8(out.stdout).map_err(|e| e.to_string())?;
    let mut files = BTreeSet::new();
    for file in output.split('\0').filter(|s| s.ends_with(".rs")) {
        if file.split('/').any(|part| ["tests", "test", "fixtures", "target", "vendor", "verify", ".git"].contains(&part)) || !root.join(file).exists() {
            continue;
        }
        files.insert(file.to_owned());
    }
    Ok(files.into_iter().collect())
}

pub fn release_gate(root: &Path) -> Result<()> {
    dispatch(root, &["status".into()])?;
    dispatch(root, &["gaps".into()])
}

pub fn report(root: &Path) -> Result<()> {
    let rows = read_rows(root)?;
    let files = git_files(root)?;
    let mut proven = 0;
    let mut blocked = 0;
    let mut waived = 0;
    println!("# Rust verification report");
    println!("\nThis report describes recorded property evidence, not a live deployment or independent review.\n");
    for row in &rows {
        match state(root, row) {
            Ok("holds") => { proven += 1; println!("PASS {}: {}", row.field(0), row.field(2)); }
            Ok(_) => { waived += 1; println!("WAIVED {}: {}", row.field(0), row.field(2)); }
            Err(e) => { blocked += 1; println!("BLOCKED {}: {e}", row.field(0)); }
        }
    }
    let mut uncovered = 0;
    for file in &files {
        if !rows.iter().any(|row| row.covers_file(file)) {
            uncovered += 1;
            println!("UNCOVERED {file}");
        }
    }
    println!("\nProven: {proven}; blocked: {blocked}; waived: {waived}; uncovered Rust files: {uncovered}");
    if proven == 0 || blocked > 0 || uncovered > 0 { return Err("recorded verification incomplete".into()); }
    Ok(())
}

pub fn dispatch(root: &Path, args: &[String]) -> Result<()> {
    if matches!(args.first().map(String::as_str), Some("init" | "add" | "run" | "sync" | "amend" | "retire" | "waive" | "history" | "mutate")) {
        return edit::dispatch(root, args);
    }
    let rows = read_rows(root)?;
    match args.first().map(String::as_str) {
        Some("status") if args.len() == 1 => {
            let mut blocked = 0;
            let mut proper = 0;
            for row in &rows {
                match state(root, row) {
                    Ok(value) => { println!("{value} {}", row.field(0)); if value == "holds" { proper += 1; } }
                    Err(e) => { blocked += 1; println!("blocked {}: {e}", row.field(0)); }
                }
            }
            if blocked > 0 || proper == 0 {
                return Err("verification ledger is not proven".into());
            }
        }
        Some("cover" | "gaps") => {
            let files = if args[0] == "gaps" && args.len() == 1 { git_files(root)? } else if args[0] == "cover" && args.len() > 1 { args[1..].to_vec() } else { return Err("usage: verify cover PATH... or verify gaps".into()); };
            let mut missing = 0;
            for file in files {
                checked_path(root, &file)?;
                let ids: Vec<_> = rows.iter().filter(|r| r.covers_file(&file)).map(|r| r.field(0)).collect();
                if ids.is_empty() { missing += 1; println!("NO RULE {file}"); }
                else { println!("covered {file}: {}", ids.join(", ")); }
            }
            if missing > 0 { return Err(format!("{missing} uncovered Rust files")); }
        }
        _ => return Err("unknown verify command".into()),
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn unsafe_paths_are_rejected() {
        for path in ["", "../src", "src/../file", "/tmp/file", "C:\\a", "src//file", "./src"] {
            assert!(!safe_rel(path), "{path}");
        }
        assert!(safe_rel("src/lib.rs"));
    }
    #[test]
    fn cover_does_not_match_sibling_prefix() {
        let mut fields = vec![String::new(); 12];
        fields[3] = "src/api".into();
        let row = Row { fields };
        assert!(row.covers_file("src/api/lib.rs"));
        assert!(!row.covers_file("src/api2/lib.rs"));
    }
}
