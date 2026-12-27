//! The address of this computer and the token of the link.

use std::fs::File;
use std::io::Read;
use std::net::{IpAddr, Ipv4Addr, UdpSocket};
use std::time::{SystemTime, UNIX_EPOCH};


// Bytes of a token: 12 hexadecimal characters, short enough to type by hand.
const TOKEN_BYTES: usize = 6;


// The address of this computer on the local network. Connecting a UDP socket
// sends nothing: it only makes the system pick the interface it would use.
pub(crate) fn lan_ip() -> IpAddr {
    let found = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0))
        .and_then(|socket| {
            socket.connect((Ipv4Addr::new(10, 255, 255, 255), 1))?;
            socket.local_addr()
        })
        .map(|address| address.ip());

    found.unwrap_or(IpAddr::V4(Ipv4Addr::LOCALHOST))
}

// A random token for the link, so nobody else on the network can control the
// computer.
pub fn new_token() -> String {
    let mut bytes = [0u8; TOKEN_BYTES];

    let random = File::open("/dev/urandom").and_then(|mut file| file.read_exact(&mut bytes));
    if random.is_err() {
        bytes.copy_from_slice(&clock_bytes());
    }

    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}


// Fallback when /dev/urandom cannot be read: the nanoseconds of the clock.
fn clock_bytes() -> [u8; TOKEN_BYTES] {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |time| time.as_nanos());

    let mut bytes = [0u8; TOKEN_BYTES];
    bytes.copy_from_slice(&nanos.to_le_bytes()[..TOKEN_BYTES]);
    bytes
}


#[cfg(test)]
mod tests {
    use super::*;


    #[test]
    fn a_token_is_12_hex_characters() {
        let token = new_token();

        assert_eq!(token.len(), 2 * TOKEN_BYTES);
        assert!(token.chars().all(|c| c.is_ascii_hexdigit()));
    }

    #[test]
    fn two_tokens_are_different() {
        assert_ne!(new_token(), new_token());
    }
}
