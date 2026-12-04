// Logning af en terminalsession til en tekstfil. Farvekoder og andre
// escape-sekvenser fjernes, så filen kan læses i en almindelig editor.
use crate::error::Result;
use crate::AppState;
use std::io::Write;
use tauri::{AppHandle, Manager};

#[derive(Default, Clone, Copy, PartialEq)]
enum St {
    #[default]
    Text,
    Esc,
    Csi,
    Osc,
    OscEsc,
}

#[derive(Default)]
pub struct Strip(St);

impl Strip {
    pub fn push(&mut self, s: &str) -> String {
        let mut out = String::with_capacity(s.len());
        for c in s.chars() {
            self.0 = match (self.0, c) {
                (St::Text, '\x1b') => St::Esc,
                (St::Text, '\r' | '\x07') => St::Text,
                // Shellen retter linjen med backspace; kun muligt inden for samme bid
                (St::Text, '\x08') => {
                    out.pop();
                    St::Text
                }
                (St::Text, c) => {
                    out.push(c);
                    St::Text
                }
                (St::Esc, '[') => St::Csi,
                (St::Esc, ']') => St::Osc,
                (St::Esc, _) => St::Text,
                (St::Csi, c) if ('\x40'..='\x7e').contains(&c) => St::Text,
                (St::Csi, _) => St::Csi,
                (St::Osc, '\x07') => St::Text,
                (St::Osc, '\x1b') => St::OscEsc,
                (St::Osc, _) => St::Osc,
                (St::OscEsc, _) => St::Text,
            };
        }
        out
    }
}

pub struct Log {
    file: std::fs::File,
    strip: Strip,
}

pub fn write(app: &AppHandle, id: &str, text: &str) {
    let st = app.state::<AppState>();
    let mut logs = st.logs.lock().unwrap();
    if let Some(l) = logs.get_mut(id) {
        let t = l.strip.push(text);
        if l.file.write_all(t.as_bytes()).is_err() {
            logs.remove(id);
        }
    }
}

#[tauri::command]
pub fn log_start(state: tauri::State<'_, AppState>, id: String, path: String) -> Result<bool> {
    let file = std::fs::OpenOptions::new().create(true).append(true).open(path)?;
    state.logs.lock().unwrap().insert(id, Log { file, strip: Strip::default() });
    Ok(true)
}

#[tauri::command]
pub fn log_stop(state: tauri::State<'_, AppState>, id: String) {
    state.logs.lock().unwrap().remove(&id);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strips_escapes_across_chunks() {
        let mut s = Strip::default();
        assert_eq!(s.push("\x1b[01;32muser@pi\x1b[0"), "user@pi");
        assert_eq!(s.push("m:~$ ls\r\n"), ":~$ ls\n");
        assert_eq!(s.push("e\x08echo"), "echo");
        assert_eq!(s.push("\x1b]0;title\x07a\x1b]2;t\x1b\\b"), "ab");
    }
}
