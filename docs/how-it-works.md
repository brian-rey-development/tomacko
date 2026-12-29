# How it works

KOReader can receive books from calibre over Wi-Fi. Tomacko speaks the same
protocol, so KOReader connects to it as if it were calibre. Nothing has to be
installed on the e-reader.

## Structure

```
apps/desktop   apps/cli
        \       /
         engine            server, sessions and deliveries
       /    |    \
protocol  ingest  storage  messages | files to books | settings and queue
             \    /
              core         books, formats and the queue
```

Dependencies only point down. `protocol` and `core` do no I/O.

## State

The engine publishes one `Snapshot`: the connection, the addresses and the
queue. Commands change it, the session reacts to it and the apps draw it. There
is no other shared state.

Only one window owns the queue. If the app is opened again, for example from
Finder, it hands its files to that window through a local socket and exits.

Closing the window does not stop the engine if there is an icon in the tray. The
window is opened again from the icon, by opening the app again or, on a Mac, from
the Dock.

## A connection

1. Discovery: KOReader broadcasts on five UDP ports. The engine answers with
   its TCP port.
2. Handshake: they check the password and the device sends the formats it
   opens, its free space and the books it has.
3. Delivery: pending books go out in order. New ones go out as they are added.
4. End: either side says goodbye. If the connection drops, the unfinished
   book returns to the queue.

A new device replaces the current one only after completing the handshake. It
waits until the current one has finished its book and heard goodbye, because
KOReader connects again if it is cut off.

## The protocol

Messages are `<length>[opcode, {payload}]`, with the length in bytes. The
reference is KOReader's `plugins/calibre.koplugin/wireless.lua`. Some
behavior is not obvious from it:

- A book cannot be interrupted. Once KOReader accepts one, it writes every byte
  it receives to the file until it has the promised length. If the file fails
  halfway, the engine fills the rest with zeros and marks it as failed. If the
  app closes, it finishes the current book first.
- The path is sent in the message and again in `metadata.lpath`. Without the
  second, KOReader 2026.07 saves a broken index and cannot connect again.
- KOReader only explains why it refused a book to calibre 4.18 or later, so the
  engine says it is 7.0.

## Books

- A book is identified by its content. Adding it twice does not duplicate it, and
  sending it again replaces the copy on the device.
- A new book gets a number if its name is taken by another. That only covers
  books KOReader received from calibre or Tomacko, because it does not report
  the files copied by hand.
- EPUB metadata comes from the file. Other formats use the file name as title.

## Files

`settings.toml` and `queue.json` live in the standard folders of each system.
Both are replaced in one step, so a crash never leaves half a file. A damaged
queue is set aside as `queue.damaged.json`.
