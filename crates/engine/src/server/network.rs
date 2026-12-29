use std::{
    net::{IpAddr, Ipv4Addr},
    time::Duration,
};

use if_addrs::Interface;
use tokio::{sync::watch, time::sleep};
use tracing::warn;

use crate::Snapshot;

const REFRESH_INTERVAL: Duration = Duration::from_secs(10);

/// The addresses of this computer on its local networks.
pub(crate) fn local_addresses() -> Vec<Ipv4Addr> {
    let interfaces = if_addrs::get_if_addrs().unwrap_or_else(|error| {
        warn!(%error, "cannot list the network interfaces");
        Vec::new()
    });
    interfaces
        .iter()
        .map(Interface::ip)
        .filter_map(|address| match address {
            IpAddr::V4(address) if !address.is_loopback() && !address.is_link_local() => {
                Some(address)
            }
            _ => None,
        })
        .collect()
}

/// Keeps the addresses current when the computer changes networks.
pub(crate) async fn track_addresses(snapshot: watch::Sender<Snapshot>) {
    loop {
        sleep(REFRESH_INTERVAL).await;
        let addresses = local_addresses();
        snapshot.send_if_modified(|snapshot| {
            let has_changed = snapshot.addresses != addresses;
            snapshot.addresses = addresses;
            has_changed
        });
    }
}
