//! `KOReader` finds the server by broadcasting a datagram to a fixed set of UDP
//! ports. Its content is irrelevant, only the reply matters.

/// The ports `KOReader` broadcasts to, in the order it tries them.
pub const BROADCAST_PORTS: [u16; 5] = [54982, 48123, 39001, 44044, 59678];

/// The reply that tells the device which TCP port to connect to. calibre puts
/// its content server port first, which `KOReader` ignores.
pub fn announcement(host_name: &str, port: u16) -> String {
    format!("calibre wireless device client (on {host_name});{port},{port}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn announcement_matches_the_pattern_koreader_expects() {
        assert_eq!(
            announcement("desk", 9090),
            "calibre wireless device client (on desk);9090,9090"
        );
    }
}
