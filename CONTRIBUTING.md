# Contributing

Before pushing:

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

## Files

- One topic per file, named after it. No `utils`, `helpers` or `common`.
- A module with parts is `part.rs` plus `part/`, never `mod.rs`.
- `lib.rs` only declares modules and exports.
- Public items first, details below, tests at the end.
- Over 300 lines, a file probably has two topics.

## Code

- Crates return typed errors.
- No `unsafe`, and no `unwrap` or `expect` outside tests.
- Add a trait when there is a second implementation, not before.
- Comments explain why, not what.
- Silence a lint with `#[expect]` and a reason, never `#[allow]`.

## Interface

- Texts live in `texts.rs` and styles in `ui/style.rs`.
- One primary action per screen.
- Blue is for what can be done or is going on. Green, amber and red are for
  success, warnings and errors.
- Icons come from [Lucide](https://lucide.dev) and always have a label. Those that
  only show it under the pointer are for well known actions.

## Tests

- Names say what is guaranteed: `a_new_book_never_overwrites_another`.
- Try protocol changes on a real KOReader too. The simulated one only knows what
  we have already learned.

## Git

Branches are `feature/...` or `fix/...`. Commits follow
[Conventional Commits](https://www.conventionalcommits.org).
