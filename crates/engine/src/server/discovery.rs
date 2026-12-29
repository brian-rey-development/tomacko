use std::{net::Ipv4Addr, time::Duration};

use inkferry_protocol::discovery::{BROADCAST_PORTS, announcement};
use tokio::{net::UdpSocket, time::sleep};
use tracing::{debug, warn};

/// Enough for the short greeting devices broadcast.
const DATAGRAM_BYTES: usize = 64;
const RETRY_DELAY: Duration = Duration::from_millis(100);

/// Opens every broadcast port that is not taken by another program.
pub(crate) async fn bind() -> Vec<UdpSocket> {
    let mut sockets = Vec::new();
    for port in BROADCAST_PORTS {
        match UdpSocket::bind((Ipv4Addr::UNSPECIFIED, port)).await {
            Ok(socket) => sockets.push(socket),
            Err(error) => warn!(port, %error, "discovery port unavailable"),
        }
    }
    sockets
}

/// Tells every device that asks which TCP port to connect to.
pub(crate) async fn respond(socket: UdpSocket, host_name: String, port: u16) {
    let reply = announcement(&host_name, port);
    let mut datagram = [0; DATAGRAM_BYTES];
    loop {
        let outcome = async {
            let (_, device) = socket.recv_from(&mut datagram).await?;
            socket.send_to(reply.as_bytes(), device).await
        };
        if let Err(error) = outcome.await {
            debug!(%error, "discovery failed");
            sleep(RETRY_DELAY).await;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn replies_to_any_datagram() {
        let server = UdpSocket::bind((Ipv4Addr::LOCALHOST, 0)).await.unwrap();
        let device = UdpSocket::bind((Ipv4Addr::LOCALHOST, 0)).await.unwrap();
        device.connect(server.local_addr().unwrap()).await.unwrap();
        tokio::spawn(respond(server, "desk".to_owned(), 9090));

        device.send(b"hello").await.unwrap();
        let mut reply = [0; 128];
        let length = device.recv(&mut reply).await.unwrap();

        assert_eq!(&reply[..length], announcement("desk", 9090).as_bytes());
    }
}
