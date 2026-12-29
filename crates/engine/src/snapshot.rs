use std::net::{Ipv4Addr, SocketAddrV4};

use inkferry_core::Queue;

/// Everything there is to know about the engine at a given moment. It is the
/// only shared state: commands write it, sessions react to it and frontends
/// show it.
#[derive(Debug, Clone)]
pub struct Snapshot {
    pub port: u16,
    /// Of this computer, in every network it is connected to.
    pub addresses: Vec<Ipv4Addr>,
    /// Whether the device can find the server by itself.
    pub is_discoverable: bool,
    pub link: Link,
    pub queue: Queue,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Link {
    Waiting { last_failure: Option<LinkFailure> },
    Connected { device: Device, is_ejecting: bool },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Device {
    pub name: String,
    pub free_bytes: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LinkFailure {
    WrongPassword,
    ConnectionLost,
}

impl Snapshot {
    /// What to type on the device if it does not find the server by itself.
    pub fn manual_addresses(&self) -> impl Iterator<Item = SocketAddrV4> {
        self.addresses
            .iter()
            .map(|address| SocketAddrV4::new(*address, self.port))
    }

    pub(crate) const fn is_ejecting(&self) -> bool {
        matches!(
            self.link,
            Link::Connected {
                is_ejecting: true,
                ..
            }
        )
    }

    /// Asks the current session to end. Returns whether there was one to ask.
    pub(crate) const fn eject(&mut self) -> bool {
        match &mut self.link {
            Link::Connected { is_ejecting, .. } if !*is_ejecting => {
                *is_ejecting = true;
                true
            }
            _ => false,
        }
    }
}
