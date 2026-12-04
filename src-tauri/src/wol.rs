// Wake-on-LAN: "magic packet" (6 × 0xFF + MAC-adressen 16 gange) som UDP-broadcast.
use crate::error::{Error, Result};
use std::net::UdpSocket;

fn packet(mac: &str) -> Option<Vec<u8>> {
    if mac.chars().any(|c| !c.is_ascii_hexdigit() && !":-. ".contains(c)) {
        return None;
    }
    let hex: String = mac.chars().filter(char::is_ascii_hexdigit).collect();
    if hex.len() != 12 {
        return None;
    }
    let m: Vec<u8> = (0..6).map(|i| u8::from_str_radix(&hex[i * 2..i * 2 + 2], 16).unwrap()).collect();
    let mut p = vec![0xff; 6];
    for _ in 0..16 {
        p.extend_from_slice(&m);
    }
    Some(p)
}

// shortcut: sendes kun til 255.255.255.255 (Windows' primære netkort); send pr. netkort, hvis nogen har flere net
#[tauri::command]
pub fn wol_send(mac: String) -> Result<bool> {
    let p = packet(&mac).ok_or_else(|| Error::key("wol.badMac"))?;
    let s = UdpSocket::bind("0.0.0.0:0")?;
    s.set_broadcast(true)?;
    for port in [9, 7] {
        s.send_to(&p, ("255.255.255.255", port))?;
    }
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn magic_packet() {
        let p = packet("AA:bb-cc.dd ee:FF").unwrap();
        assert_eq!(p.len(), 102);
        assert_eq!(&p[6..12], &[0xaa, 0xbb, 0xcc, 0xdd, 0xee, 0xff]);
        assert!(packet("aa:bb:cc:dd:ee").is_none());
        assert!(packet("aa:bb:cc:dd:ee:gg").is_none());
    }
}
