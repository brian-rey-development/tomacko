//! A device that behaves like `KOReader`'s `wireless.lua`, including how it
//! switches from JSON to raw bytes and back.

use std::{collections::VecDeque, net::Ipv4Addr};

use bytes::BytesMut;
use serde_json::{Value, json};
use sha1::{Digest, Sha1};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpStream,
};
use tomacko_protocol::{Opcode, decode, encode};

#[derive(Debug, PartialEq)]
pub(crate) enum Event {
    Received { path: String, content: Vec<u8> },
    WrongPassword,
    Ejected,
    Closed,
}

#[derive(Default)]
pub(crate) struct Profile {
    pub(crate) password: Option<&'static str>,
    pub(crate) shelf: Vec<Value>,
    pub(crate) store_id: Option<&'static str>,
    pub(crate) free_bytes: u64,
    /// The reasons to refuse the next books with.
    pub(crate) refusals: VecDeque<&'static str>,
    /// Whether it leaves as soon as a book starts to arrive.
    pub(crate) is_hanging_up: bool,
}

pub(crate) struct KoReader {
    stream: TcpStream,
    received: BytesMut,
    profile: Profile,
}

impl KoReader {
    pub(crate) async fn connect(port: u16, profile: Profile) -> Self {
        Self {
            stream: TcpStream::connect((Ipv4Addr::LOCALHOST, port))
                .await
                .unwrap(),
            received: BytesMut::new(),
            profile,
        }
    }

    /// Answers the server until something worth checking happens.
    pub(crate) async fn next_event(&mut self) -> Event {
        loop {
            let Some((opcode, request)) = self.receive().await else {
                return Event::Closed;
            };
            match opcode {
                Opcode::GET_INITIALIZATION_INFO => self.introduce(&request).await,
                Opcode::GET_DEVICE_INFORMATION => {
                    let device_info = json!({
                        "device_name": "KOReader (Test)",
                        "device_store_uuid": self.profile.store_id,
                    });
                    self.accept(json!({ "device_info": device_info })).await;
                }
                Opcode::FREE_SPACE => {
                    let bytes = self.profile.free_bytes;
                    self.accept(json!({"free_space_on_device": bytes})).await;
                }
                Opcode::GET_BOOK_COUNT => {
                    let books = self.profile.shelf.clone();
                    self.accept(json!({"count": books.len()})).await;
                    for book in books {
                        self.accept(book).await;
                    }
                }
                Opcode::SEND_BOOK => {
                    if let Some(event) = self.take_book(&request).await {
                        return event;
                    }
                }
                Opcode::DISPLAY_MESSAGE => {
                    assert_eq!(request["messageKind"], 1);
                    return Event::WrongPassword;
                }
                Opcode::NOOP if request["ejecting"] == true => {
                    self.accept(json!([])).await;
                    return Event::Ejected;
                }
                _ => self.accept(json!([])).await,
            }
        }
    }

    /// Confirms the last book and then does what `KOReader` does when the user
    /// taps "Disconnect".
    pub(crate) async fn confirm_and_disconnect(&mut self) {
        self.receive().await;
        self.accept(json!({"free_space_on_device": 0})).await;
        self.send(Opcode::NOOP, json!([])).await;
    }

    async fn introduce(&mut self, request: &Value) {
        let challenge = request["passwordChallenge"].as_str().unwrap();
        let password_hash = self.profile.password.map_or_else(String::new, |password| {
            format!("{:x}", Sha1::digest(format!("{password}{challenge}")))
        });
        self.accept(json!({
            "acceptedExtensions": ["epub", "txt"],
            "passwordHash": password_hash,
        }))
        .await;
    }

    async fn take_book(&mut self, request: &Value) -> Option<Event> {
        if let Some(reason) = self.profile.refusals.pop_front() {
            self.send(Opcode::ERROR, json!({ "message": reason })).await;
            return None;
        }
        assert_eq!(request["metadata"]["lpath"], request["lpath"]);
        self.accept(json!([])).await;
        if self.profile.is_hanging_up {
            self.stream.shutdown().await.unwrap();
            return Some(Event::Closed);
        }
        let length = request["length"].as_u64().unwrap();
        self.profile.free_bytes = self.profile.free_bytes.saturating_sub(length);
        let length = usize::try_from(length).unwrap();
        while self.received.len() < length {
            assert_ne!(self.stream.read_buf(&mut self.received).await.unwrap(), 0);
        }
        Some(Event::Received {
            path: request["lpath"].as_str().unwrap().to_owned(),
            content: self.received.split_to(length).to_vec(),
        })
    }

    async fn receive(&mut self) -> Option<(Opcode, Value)> {
        loop {
            if let Some(frame) = decode(&mut self.received).unwrap() {
                return Some((frame.opcode, frame.parse().unwrap()));
            }
            if matches!(
                self.stream.read_buf(&mut self.received).await,
                Ok(0) | Err(_)
            ) {
                return None;
            }
        }
    }

    async fn accept(&mut self, reply: Value) {
        self.send(Opcode::OK, reply).await;
    }

    async fn send(&mut self, opcode: Opcode, payload: Value) {
        self.stream
            .write_all(&encode(opcode, &payload).unwrap())
            .await
            .unwrap();
    }
}
