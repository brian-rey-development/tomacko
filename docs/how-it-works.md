# How it works

KOReader can receive books from calibre over Wi-Fi. Inkferry speaks the same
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

## A connection

1. **Discovery.** KOReader broadcasts on five UDP ports. The engine answers with
   its TCP port.
2. **Handshake.** They check the password and the device sends the formats it
   opens, its free space and the books it has.
3. **Delivery.** Pending books go out in order. New ones go out as they are added.
4. **End.** Either side says goodbye. If the connection drops, the unfinished
   book returns to the queue.

A new device replaces the current one only after completing the handshake.

## The protocol

Messages are `<length>[opcode, {payload}]`, with the length in bytes. The
reference is KOReader's `plugins/calibre.koplugin/wireless.lua`. Three details
are easy to get wrong:

- **A book cannot be interrupted.** Once KOReader accepts one, it writes every
  byte it receives to the file until it has the promised length. If the file
  fails halfway, the engine fills the rest with zeros and marks it as failed. If
  the app closes, it finishes the current book first.
- **The path is sent twice**, in the message and in `metadata.lpath`. Without the
  second, KOReader 2026.07 saves a broken index and cannot connect again.
- **Errors need a recent calibre.** KOReader only explains why it refused a book
  to version 4.18 or later, so the engine says it is 7.0.

## Books

- A book is identified by its content. Adding it twice does not duplicate it, and
  sending it again replaces the copy on the device.
- A new book never overwrites another. If the name is taken, it gets a number.
- EPUB metadata comes from the file. Other formats use the file name as title.

## Files

`settings.toml` and `queue.json` live in the standard folders of each system.
Both are replaced in one step, so a crash never leaves half a file. A damaged
queue is set aside as `queue.damaged.json`.
