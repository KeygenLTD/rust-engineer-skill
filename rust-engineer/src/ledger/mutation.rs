//! Tek bir açıkça belirtilmiş Rust mutasyonunu izole kopyada çalıştırır.
//! Bağımlılıklar: Rust std, Git ve projenin kendi doğrulama komutu.
use super::*;
use std::io::Write;

struct Temp(PathBuf);
impl Drop for Temp {
    fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); }
}

fn copy_project(root: &Path) -> Result<Temp> {
    let dir = Temp(crate::output_dir()?);
    let out = Command::new("git").args(["ls-files","-z","--cached","--others","--exclude-standard"]).current_dir(root).output().map_err(|e| e.to_string())?;
    if !out.status.success() { return Err("git file listing failed".into()); }
    let list = String::from_utf8(out.stdout).map_err(|e| e.to_string())?;
    for name in list.split('\0').filter(|n| !n.is_empty() && !n.starts_with("verify/")) {
        let src = checked_path(root,name)?;
        if !src.is_file() { return Err(format!("not a regular file: {name}")); }
        let dest = dir.0.join(name);
        fs::create_dir_all(dest.parent().ok_or("no parent")?).map_err(|e| e.to_string())?;
        fs::copy(src,dest).map_err(|e| e.to_string())?;
    }
    Ok(dir)
}

fn check(root: &Path, row: &Row) -> Result<(bool,bool,String)> {
    let shell = if cfg!(windows) { "cmd" } else { "sh" };
    let flag = if cfg!(windows) { "/C" } else { "-c" };
    let result = Command::new(shell).args([flag,row.field(5)]).current_dir(root)
        .env_remove("CARGO_TARGET_DIR").env_remove("NODE_TEST_CONTEXT").output().map_err(|e| e.to_string())?;
    let output = format!("{}\n{}",String::from_utf8_lossy(&result.stdout),String::from_utf8_lossy(&result.stderr)).replace("\r\n","\n");
    let asserted = output.lines().any(|l| l.starts_with("FAIL ") || l.starts_with("test result: FAILED."));
    let bounded = row.field(6) == "exhaustive" && output.lines().any(|l| l == "BOUNDED" || l.starts_with("BOUNDED "));
    Ok((result.status.success() && !asserted && !bounded && crate::evidence::passed(&output), asserted && !bounded && !result.status.success() && result.status.code().is_some(), output))
}

pub(super) fn measure(root: &Path, row: &Row, file: &str, find: &str, replacement: &str, replace_red: bool) -> Result<()> {
    if row.field(1) == "waived" || !file.ends_with(".rs") || !row.covers_file(file) || find == replacement {
        return Err("mutation must change covered Rust production code".into());
    }
    if file.split('/').any(|p| ["tests","test","fixtures","target","verify"].contains(&p)) { return Err("mutation cannot edit a test or evidence file".into()); }
    let hash = hash_covers(root,row)?;
    if row.field(4) != hash || row.field(11) != hash || row.field(8) != "holds" { return Err("run and sync current property first".into()); }
    let path = checked_path(root,file)?;
    let source = fs::read_to_string(path).map_err(|e| e.to_string())?;
    if source.matches(find).count() != 1 { return Err("find text must occur exactly once".into()); }
    let copy = copy_project(root)?;
    if hash_covers(&copy.0,row)? != hash { return Err("isolated copy does not match covered source".into()); }
    let (green,_,output) = check(&copy.0,row)?;
    if !green { return Err(format!("baseline failed in isolated copy:\n{output}")); }
    let copy_file = checked_path(&copy.0,file)?;
    fs::write(&copy_file,source.replacen(find,replacement,1)).map_err(|e| e.to_string())?;
    let (green,asserted,output) = check(&copy.0,row)?;
    if green { return Err("mutation survived; strengthen the property test".into()); }
    if !asserted { return Err(format!("mutation failed without a recognized assertion verdict; not evidence:\n{output}")); }
    if hash_covers(root,row)? != hash { return Err("original covered source changed during mutation".into()); }
    let body = format!("FAIL mutation caught by property check\n{output}");
    let mut digest = sha256::Sha256::new();
    digest.update(body.as_bytes());
    let command = row.field(5).split_whitespace().collect::<Vec<_>>().join(" ");
    let evidence = format!("# made by rust-engineer verify mutate\n# command: {command}\n# defect: hash={hash} {file}: {find} -> {replacement}\n# exit: assertion-failed\n# digest: {}\n{body}", &digest.hex()[..16]);
    checked_path(root,"verify/red")?;
    let dest = root.join(format!("verify/red/{}.txt", row.field(0)));
    if replace_red && dest.exists() {
        let previous = checked_path(root, &format!("verify/red/{}.txt", row.field(0)))?;
        if !previous.is_file() { return Err("red evidence is not a regular file".into()); }
        let archive = dest.with_extension(format!("{}.txt", std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_err(|e| e.to_string())?.as_nanos()));
        fs::hard_link(&previous, &archive).map_err(|e| format!("cannot archive old evidence: {e}"))?;
        fs::remove_file(&previous).map_err(|e| e.to_string())?;
    }
    let mut out = fs::OpenOptions::new().write(true).create_new(true).open(&dest).map_err(|e| format!("red evidence not overwritten: {e}"))?;
    out.write_all(evidence.as_bytes()).map_err(|e| e.to_string())?;
    out.sync_all().map_err(|e| e.to_string())?;
    edit::history(root,row,"mutate","one explicit mutation caught in isolated copy")?;
    println!("CAUGHT mutation; evidence {}",dest.display());
    Ok(())
}
