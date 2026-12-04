// Sikkerhedskopi af hosts (med adgangskoder), kendte host keys, snippets og
// indstillinger i én fil, krypteret med en adgangskode brugeren vælger.
// DPAPI er bundet til brugerkontoen, så adgangskoderne dekrypteres og lægges
// i den krypterede fil – så kan den læses på en anden pc.
use crate::error::{Error, Result};
use crate::store::{self, Host};
use aes_gcm::aead::{Aead, KeyInit};
use aes_gcm::{Aes256Gcm, Nonce};
use base64::{engine::general_purpose::STANDARD as B64, Engine};
use ring::pbkdf2;
use ring::rand::{SecureRandom, SystemRandom};
use serde_json::{json, Value};
use std::num::NonZeroU32;

const ITER: u32 = 300_000;

fn derive(pw: &str, salt: &[u8]) -> Aes256Gcm {
    let mut key = [0u8; 32];
    pbkdf2::derive(pbkdf2::PBKDF2_HMAC_SHA256, NonZeroU32::new(ITER).unwrap(), salt, pw.as_bytes(), &mut key);
    Aes256Gcm::new_from_slice(&key).unwrap()
}

fn seal(pw: &str, plain: &[u8]) -> Value {
    let (mut salt, mut nonce) = ([0u8; 16], [0u8; 12]);
    let rng = SystemRandom::new();
    rng.fill(&mut salt).unwrap();
    rng.fill(&mut nonce).unwrap();
    let data = derive(pw, &salt).encrypt(Nonce::from_slice(&nonce), plain).unwrap();
    json!({ "skal": "backup", "v": 1, "salt": B64.encode(salt), "nonce": B64.encode(nonce), "data": B64.encode(data) })
}

fn open(pw: &str, v: &Value) -> Result<Vec<u8>> {
    let field = |k: &str| v[k].as_str().and_then(|s| B64.decode(s).ok()).ok_or_else(|| Error::key("bak.badFile"));
    if v["skal"] != "backup" {
        return Err(Error::key("bak.badFile"));
    }
    let (salt, nonce, data) = (field("salt")?, field("nonce")?, field("data")?);
    if nonce.len() != 12 {
        return Err(Error::key("bak.badFile"));
    }
    derive(pw, &salt).decrypt(Nonce::from_slice(&nonce), data.as_ref()).map_err(|_| Error::key("bak.badPassword"))
}

#[tauri::command]
pub fn backup_export(path: String, password: String, settings: Value) -> Result<bool> {
    let hosts: Vec<Host> = store::read_hosts()
        .into_iter()
        .map(|mut h| {
            h.password = store::dec(&h.password);
            h.passphrase = store::dec(&h.passphrase);
            h
        })
        .collect();
    let payload = json!({ "hosts": hosts, "known": store::read_known(), "snippets": store::snippets_get(), "settings": settings });
    let file = seal(&password, payload.to_string().as_bytes());
    std::fs::write(path, serde_json::to_string_pretty(&file).map_err(Error::msg)?)?;
    Ok(true)
}

// Flettes ind: hosts med samme id overskrives, andre tilføjes; snippets tilføjes, hvis kommandoen ikke findes
#[tauri::command]
pub fn backup_import(path: String, password: String) -> Result<Value> {
    let file: Value = serde_json::from_str(&std::fs::read_to_string(path)?).map_err(|_| Error::key("bak.badFile"))?;
    let p: Value = serde_json::from_slice(&open(&password, &file)?).map_err(|_| Error::key("bak.badFile"))?;
    let incoming: Vec<Host> = serde_json::from_value(p["hosts"].clone()).unwrap_or_default();
    let mut hosts = store::read_hosts();
    for mut h in incoming.into_iter().filter(|h| !h.id.is_empty()) {
        h.password = store::enc(&h.password);
        h.passphrase = store::enc(&h.passphrase);
        match hosts.iter_mut().find(|x| x.id == h.id) {
            Some(x) => *x = h,
            None => hosts.push(h),
        }
    }
    store::write_hosts(&hosts)?;

    let mut known = store::read_known();
    if let Some(k) = p["known"].as_object() {
        known.extend(k.iter().filter_map(|(k, v)| Some((k.clone(), v.as_str()?.to_string()))));
    }
    store::write_known(&known)?;

    let mut snippets = store::snippets_get();
    for s in p["snippets"].as_array().into_iter().flatten() {
        if !snippets.iter().any(|x| x["cmd"] == s["cmd"]) {
            snippets.push(s.clone());
        }
    }
    store::snippets_set(snippets)?;
    Ok(json!({ "hosts": p["hosts"].as_array().map_or(0, |a| a.len()), "settings": p["settings"] }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seal_and_open() {
        let v = seal("hemmelig", b"data");
        assert_eq!(open("hemmelig", &v).unwrap(), b"data");
        assert_eq!(open("forkert", &v).unwrap_err().key, Some("bak.badPassword"));
        assert_eq!(open("hemmelig", &json!({})).unwrap_err().key, Some("bak.badFile"));
    }
}
