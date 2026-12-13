// Wake-on-LAN: "magic packet" (6 × 0xFF + MAC-adressen 16 gange) som UDP-broadcast.
use crate::error::{Error, Result};
use std::net::{Ipv4Addr, UdpSocket};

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

// Netkortets broadcast-adresse (fx 192.168.1.255 for 192.168.1.20/24)
fn broadcast(ip: Ipv4Addr, mask: Ipv4Addr) -> Ipv4Addr {
    Ipv4Addr::from(u32::from(ip) | !u32::from(mask))
}

// Sendes ud på hvert IPv4-netkort (ellers vælger Windows kun ét), både til netkortets
// egen broadcast-adresse og til 255.255.255.255
#[tauri::command]
pub fn wol_send(mac: String) -> Result<bool> {
    let p = packet(&mac).ok_or_else(|| Error::key("wol.badMac"))?;
    let mut sent = false;
    for i in if_addrs::get_if_addrs()?.into_iter().filter(|i| !i.is_loopback()) {
        let if_addrs::IfAddr::V4(a) = i.addr else { continue };
        let Ok(s) = UdpSocket::bind((a.ip, 0)) else { continue };
        if s.set_broadcast(true).is_err() {
            continue;
        }
        for to in [broadcast(a.ip, a.netmask), Ipv4Addr::BROADCAST] {
            for port in [9, 7] {
                sent |= s.send_to(&p, (to, port)).is_ok();
            }
        }
    }
    if sent { Ok(true) } else { Err(Error::key("wol.noNet")) }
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

    #[test]
    fn broadcast_address() {
        assert_eq!(broadcast("192.168.1.20".parse().unwrap(), "255.255.255.0".parse().unwrap()), Ipv4Addr::new(192, 168, 1, 255));
        assert_eq!(broadcast("10.1.2.3".parse().unwrap(), "255.255.0.0".parse().unwrap()), Ipv4Addr::new(10, 1, 255, 255));
    }
}
