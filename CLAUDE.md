# pr-tour

A native macOS app (Rust + gpui) that turns a GitHub PR into a guided tour
built by Claude Code. It is a standalone tool meant for other people to install
and use, so nothing may assume one person's machine or setup.

`README.md` describes the behaviour and has a file-by-file layout table. Update
it in the same change when behaviour, options, keys or files change.

## Commands

```sh
cargo build --locked
cargo test --locked
cargo run -- --help
```

If `cargo` is not found, add `~/.cargo/bin` to `PATH`. A first build takes a
while because of gpui.

## Rules that are easy to break

- **Tour sessions are read-only.** `src/gate.rs` decides which tools a session
  may use. PR text is written by other people and reaches Claude, so treat it as
  hostile: allow only what is known to be a read, and add a test for every
  command form you allow or deny.
- **GitHub writes happen only on a user's action in the app**: submitting a
  review, replying to a thread, resolving or unresolving one.
- **No API key and no model code.** Everything goes through the `claude` CLI
  (`src/claude.rs`) and `gh` (`src/github.rs`).
- **Sessions are tied to their working directory.** Every run for a PR must use
  the same one (`working_dir` in `src/app.rs`), or fork and resume fail.
- **Every hunk is in exactly one stop**; `Tour::reconcile` enforces it.
- Cached and saved files (`~/.cache/pr-tour`, `~/.local/state/pr-tour`) outlive
  a version. New fields need `#[serde(default)]` or equivalent.

## Tests

Tests sit in each module; UI tests use `#[gpui::test]` and drive the real views
with simulated keys and clicks. Tests must not touch the network, the real
`~/.cache` or `~/.local/state`, or start `claude`.

## Board

`KANBAN.md` is the project board; its format is described at the top.
