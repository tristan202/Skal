// Lokal terminal (PowerShell, kommandoprompt, WSL) i en fane, via Windows' ConPTY.
// Bruger samme sessionId-skrivning/størrelse/afbrydelse som SSH-fanerne.
use crate::error::{Error, Result};
use crate::ssh::Utf8Dec;
use crate::AppState;
use portable_pty::{native_pty_system, ChildKiller, CommandBuilder, MasterPty, PtySize};
use serde_json::{json, Value};
use std::io::{Read, Write};
use std::sync::Mutex;
use tauri::ipc::Channel;
use tauri::{AppHandle, Emitter, Manager};

pub struct Pty {
    writer: Mutex<Box<dyn Write + Send>>,
    master: Mutex<Box<dyn MasterPty + Send>>,
    killer: Mutex<Box<dyn ChildKiller + Send + Sync>>,
    gen: u64,
}

impl Pty {
    pub fn write(&self, d: &str) {
        let mut w = self.writer.lock().unwrap();
        let _ = w.write_all(d.as_bytes()).and_then(|_| w.flush());
    }
    pub fn resize(&self, cols: u32, rows: u32) {
        let _ = self.master.lock().unwrap().resize(size(cols, rows));
    }
    pub fn kill(&self) {
        let _ = self.killer.lock().unwrap().kill();
    }
}

fn size(cols: u32, rows: u32) -> PtySize {
    PtySize { cols: cols.max(2) as u16, rows: rows.max(1) as u16, pixel_width: 0, pixel_height: 0 }
}

fn in_path(exe: &str) -> bool {
    std::env::var_os("PATH").is_some_and(|p| std::env::split_paths(&p).any(|d| d.join(exe).is_file()))
}

// Skaller der findes på denne pc: [{ id, name }]
#[tauri::command]
pub fn local_shells() -> Vec<Value> {
    let mut v = vec![json!({ "id": "powershell", "name": "Windows PowerShell" })];
    if in_path("pwsh.exe") {
        v.insert(0, json!({ "id": "pwsh", "name": "PowerShell 7" }));
    }
    v.push(json!({ "id": "cmd", "name": "Command Prompt" }));
    if in_path("wsl.exe") {
        v.push(json!({ "id": "wsl", "name": "WSL" }));
    }
    v
}

#[tauri::command]
pub fn local_start(app: AppHandle, session_id: String, shell: String, cols: u32, rows: u32, on_data: Channel<String>) -> Result<bool> {
    let exe = match shell.as_str() {
        "pwsh" => "pwsh.exe",
        "cmd" => "cmd.exe",
        "wsl" => "wsl.exe",
        _ => "powershell.exe",
    };
    let pair = native_pty_system().openpty(size(cols, rows)).map_err(Error::msg)?;
    let mut cmd = CommandBuilder::new(exe);
    if let Some(home) = dirs::home_dir() {
        cmd.cwd(home);
    }
    let mut child = pair.slave.spawn_command(cmd).map_err(Error::msg)?;
    drop(pair.slave);
    let mut reader = pair.master.try_clone_reader().map_err(Error::msg)?;
    let writer = pair.master.take_writer().map_err(Error::msg)?;

    let st = app.state::<AppState>();
    let gen = st.next_id();
    let pty = Pty { writer: Mutex::new(writer), master: Mutex::new(pair.master), killer: Mutex::new(child.clone_killer()), gen };
    if let Some(old) = st.ptys.lock().unwrap().insert(session_id.clone(), pty) {
        old.kill();
    }

    let (a, id) = (app.clone(), session_id.clone());
    std::thread::spawn(move || {
        let mut dec = Utf8Dec::default();
        let mut buf = [0u8; 8192];
        while let Ok(n) = reader.read(&mut buf) {
            if n == 0 {
                break;
            }
            let text = dec.push(&buf[..n]);
            if !text.is_empty() {
                crate::log::write(&a, &id, &text);
                if on_data.send(text).is_err() {
                    break;
                }
            }
        }
    });
    // ConPTY giver ikke EOF, når skallen afslutter – vent på processen i stedet.
    // Når den fjernes fra listen, lukkes pty'en, og læsetråden stopper.
    std::thread::spawn(move || {
        let _ = child.wait();
        let st = app.state::<AppState>();
        let old = {
            let mut m = st.ptys.lock().unwrap();
            if m.get(&session_id).is_some_and(|p| p.gen == gen) { m.remove(&session_id) } else { None }
        };
        if old.is_some() {
            drop(old);
            let _ = app.emit("ssh-closed", json!({ "id": session_id, "msg": "", "exited": true }));
        }
    });
    Ok(true)
}
