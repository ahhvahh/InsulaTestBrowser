//! Development-only local browser sessions. No MCP access or profile encryption yet.
use anyhow::{bail, Context, Result};
use fs2::FileExt;
use serde::{Deserialize, Serialize};
use std::{fs::{self, DirBuilder, File, OpenOptions}, io::Write, os::unix::fs::{DirBuilderExt, OpenOptionsExt, PermissionsExt}, path::{Path, PathBuf}, process::{Command, Stdio}, sync::{Arc, atomic::{AtomicBool, Ordering}}, time::{Duration, Instant}};

const IMAGE: &str = "localhost/thalamus-browser:dev";
#[derive(Serialize, Deserialize)]
struct Session { id: String, name: String, purpose: String, created_at: i64 }

fn valid_name(s: &str) -> bool {
    !s.is_empty() && s.len() <= 64 && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}
fn private_dir(p: &Path) -> Result<()> {
    if !p.exists() { DirBuilder::new().mode(0o700).create(p)?; }
    let m=fs::symlink_metadata(p)?;
    if !m.is_dir() || m.permissions().mode() & 0o077 != 0 { bail!("directory must be private and not a symlink: {}",p.display()); }
    Ok(())
}
fn root() -> Result<PathBuf> {
    let home=PathBuf::from(std::env::var_os("THALAMUS_HOME").context("set THALAMUS_HOME to an existing private directory")?);
    private_dir(&home)?;
    let root=home.join("sessions");
    private_dir(&root)?;
    let root=root.canonicalize()?;
    if root.to_str().filter(|s| !s.contains(',') && !s.contains('\n')).is_none() { bail!("unsupported storage path"); }
    Ok(root)
}
fn locked(root: &Path) -> Result<File> {
    let f=OpenOptions::new().read(true).write(true).create(true).mode(0o600).open(root.join(".lock"))?;
    FileExt::try_lock_exclusive(&f).context("another session command is active")?;
    Ok(f)
}
fn load(root: &Path,name:&str)->Result<(PathBuf,Session)> {
    if !valid_name(name) { bail!("invalid session name"); }
    let dir=root.join(name);
    if !dir.is_dir() { bail!("session not found"); }
    private_dir(&dir)?;
    let s:Session=serde_json::from_slice(&fs::read(dir.join("session.json"))?)?;
    if s.name!=name || uuid::Uuid::parse_str(&s.id).is_err() { bail!("invalid session metadata"); }
    Ok((dir,s))
}
fn container(s:&Session)->String { format!("thalamus-{}",s.id) }
fn podman(args:&[&str])->Result<()> {
    if !Command::new("podman").args(args).status()?.success() { bail!("Podman command failed"); }
    Ok(())
}
fn rootless()->Result<()> {
    let out=Command::new("podman").args(["info","--format","{{.Host.Security.Rootless}}"]).output()?;
    if !out.status.success() || String::from_utf8_lossy(&out.stdout).trim()!="true" { bail!("rootless Podman required"); }
    Ok(())
}
fn exists(name:&str)->Result<bool> {
    match Command::new("podman").args(["container","exists",name]).status()?.code() {
        Some(0)=>Ok(true),Some(1)=>Ok(false),_=>bail!("cannot inspect container")
    }
}
fn stop(name:&str)->Result<()> {
    if exists(name)? {
        podman(&["stop","--time","30",name])?;
        podman(&["rm",name])?;
    }
    Ok(())
}
fn mount(dir:&Path)->Result<String> {
    private_dir(dir)?;
    Ok(format!("type=bind,source={},destination=/state",dir.to_str().context("invalid storage path")?))
}
fn initialize_password(dir:&Path)->Result<()> {
    if dir.join("vnc.pass").exists() { return Ok(()); }
    let mount=mount(dir)?;
    eprintln!("Set a separate VNC password (not your website password).");
    podman(&["run","--rm","-it","--network=none","--userns=keep-id:uid=1000,gid=1000","--mount",&mount,"--entrypoint","x11vnc",IMAGE,"-storepasswd","/state/vnc.pass"])?;
    if !dir.join("vnc.pass").is_file() { bail!("VNC password was not created"); }
    fs::set_permissions(dir.join("vnc.pass"),fs::Permissions::from_mode(0o600))?;
    Ok(())
}
fn connect(dir:&Path,s:&Session)->Result<()> {
    if std::env::var("THALAMUS_DEV_BROWSER").as_deref()!=Ok("1") {
        bail!("development only: profile is not encrypted by Thalamus; use synthetic accounts and set THALAMUS_DEV_BROWSER=1");
    }
    rootless()?;
    let name=container(s);
    if exists(&name)? { bail!("container already exists; run session hibernate first"); }
    initialize_password(dir)?;
    let mount=mount(dir)?;
    let cancel=Arc::new(AtomicBool::new(false));
    let signal=cancel.clone();
    ctrlc::set_handler(move || { signal.store(true,Ordering::SeqCst); })?;
    podman(&["run","-d","--name",&name,"--userns=keep-id:uid=1000,gid=1000","--mount",&mount,"--publish","127.0.0.1::6080","--memory","2g","--cpus","2","--pids-limit","512","--shm-size","256m",IMAGE])?;
    // Cleanup is attempted even if port discovery or output fails.
    let run=(||->Result<()> {
        let out=Command::new("podman").args(["port",&name,"6080/tcp"]).output()?;
        if !out.status.success() { bail!("cannot discover local port"); }
        let binding=String::from_utf8(out.stdout)?;
        let port=binding.trim().strip_prefix("127.0.0.1:").context("unexpected port binding")?.parse::<u16>()?;
        let mut stdout=std::io::stdout().lock();
        writeln!(stdout,"Session: {}\nLocal URL: http://127.0.0.1:{}/vnc.html\nSSH tunnel from another computer: ssh -N -L {}:127.0.0.1:{} USER@HOST\nAccess closes in 600 seconds or on Ctrl+C.",s.name,port,port,port)?;
        stdout.flush()?;
        drop(stdout);
        let started=Instant::now();
        while !cancel.load(Ordering::SeqCst) && started.elapsed()<Duration::from_secs(600) {
            let status=Command::new("podman").args(["inspect","--format","{{.State.Running}}",&name]).stderr(Stdio::null()).output()?;
            if !status.status.success() || String::from_utf8_lossy(&status.stdout).trim()!="true" { bail!("browser container stopped; inspect Podman logs"); }
            std::thread::sleep(Duration::from_secs(1));
        }
        Ok(())
    })();
    let cleanup=stop(&name);
    cleanup.context("container cleanup failed; run session hibernate")?;
    run?;
    println!("Session stopped; local profile retained.");
    Ok(())
}
pub(crate) fn cli(args:&[String])->Result<()> {
    let root=root()?;
    let _guard=locked(&root)?;
    let cmd=args.first().map(String::as_str).unwrap_or("");
    if cmd=="list" {
        let mut sessions=Vec::new();
        for entry in fs::read_dir(&root)? {
            let entry=entry?;
            if entry.file_type()?.is_dir() {
                let name=entry.file_name().to_string_lossy().into_owned();
                let (_,s)=load(&root,&name)?;
                sessions.push(s);
            }
        }
        sessions.sort_by(|a,b|a.name.cmp(&b.name));
        print!("{}",serde_yaml::to_string(&sessions)?);
        return Ok(());
    }
    let name=args.get(1).context("session name required")?;
    if !valid_name(name) { bail!("invalid session name"); }
    match cmd {
        "create"=>{
            if args.len()!=4 || args[2]!="--purpose" || args[3].trim().is_empty() || args[3].len()>4096 { bail!("usage: session create NAME --purpose DESCRIPTION"); }
            let dir=root.join(name);
            DirBuilder::new().mode(0o700).create(&dir)?;
            let s=Session{id:uuid::Uuid::now_v7().to_string(),name:name.clone(),purpose:args[3].clone(),created_at:super::now()?};
            let mut file=OpenOptions::new().write(true).create_new(true).mode(0o600).open(dir.join("session.json"))?;
            serde_json::to_writer_pretty(&mut file,&s)?;
            file.sync_all()?;
            print!("{}",serde_yaml::to_string(&s)?);
        }
        "inspect"=>{ let (_,s)=load(&root,name)?; print!("{}",serde_yaml::to_string(&s)?); }
        "connect"|"restore"=>{ let (dir,s)=load(&root,name)?; connect(&dir,&s)?; }
        "hibernate"=>{ let (_,s)=load(&root,name)?; rootless()?; stop(&container(&s))?; println!("Session stopped; local profile retained."); }
        "close"=>{
            if args.get(2).map(String::as_str)!=Some("--confirm") { bail!("session close NAME --confirm required"); }
            let (dir,s)=load(&root,name)?;
            rootless()?;
            stop(&container(&s))?;
            fs::remove_dir_all(dir)?;
            println!("Local session files removed; physical erasure not guaranteed.");
        }
        _=>bail!("session commands: create, list, inspect, connect, restore, hibernate, close")
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn names() { assert!(valid_name("investigativa_1")); for s in ["","../x","a/b",".","a b","a\n"] { assert!(!valid_name(s)); } }
}
