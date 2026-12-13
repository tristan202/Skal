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

// Den igangværende linje holdes tilbage, til den er færdig, så shellens rettelser med
// backspace virker, også når de kommer i en senere bid end teksten
#[derive(Default)]
pub struct Strip(St, String);

impl Strip {
    pub fn push(&mut self, s: &str) -> String {
        let mut out = String::new();
        for c in s.chars() {
            self.0 = match (self.0, c) {
                (St::Text, '\x1b') => St::Esc,
                (St::Text, '\r' | '\x07') => St::Text,
                (St::Text, '\x08') => {
                    self.1.pop();
                    St::Text
                }
                (St::Text, '\n') => {
                    out.push_str(&self.1);
                    out.push('\n');
                    self.1.clear();
                    St::Text
                }
                (St::Text, c) => {
                    self.1.push(c);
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

// Den sidste, ufærdige linje (fx prompten) kommer med, når logningen stopper
impl Drop for Log {
    fn drop(&mut self) {
        let _ = self.file.write_all(self.strip.1.as_bytes());
    }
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
        assert_eq!(s.push("\x1b[01;32muser@pi\x1b[0"), "");
        assert_eq!(s.push("m:~$ ls\r\n"), "user@pi:~$ ls\n");
        assert_eq!(s.push("e"), "");
        assert_eq!(s.push("\x08echo x\n"), "echo x\n");
        assert_eq!(s.push("\x1b]0;title\x07a\x1b]2;t\x1b\\b\n"), "ab\n");
    }
}
