# Board

<!--
This file is the project's kanban board and its only state. The lead session
keeps it up to date; people can edit it too.

Format:
  ## Column name
  - [ ] **T-001** Card title
    Indented lines under a card are its detail (notes, worker, branch).

Card ids are T-001, T-002, ... and never reused. Move a card by moving its
lines to another column. Check the box (- [x]) when the card is finished and
move it to Done.

A card that cannot move until something outside the lead's reach changes (the
person paused it, a decision or a credential is missing) is blocked: mark it
- [~] and give the reason as its first detail line. A blocked card is not
open: autopilot does not count it or pick it up. Set it back to - [ ] when
the block is lifted.
-->

## Backlog

- [ ] **T-011** Make pr-tour easy to install
    Today the only route is building from source with Rust. Versioned releases with a ready-built Mac app or binary, possibly Homebrew.
    Clear message when gh or claude is missing or signed out. Publishing a release needs the person's go-ahead.
    Checked: a missing gh is reported clearly. An invalid login shows only "Bad credentials (HTTP 401)"; it should say to run gh auth login.
    There is no --version option; add one before the first release.
    A Mac app opened from Finder gets a short PATH without /opt/homebrew/bin, so it would not find gh or claude; look in the usual places too.
    The release binary is 21 MB and links only system libraries, so it can be shipped as a single file. Signing and notarising are still open.
- [ ] **T-004** Carry pending comments over to the new tour after a push
    Builds on T-003. Comments whose line is gone must stay visible, not vanish.
- [ ] **T-007** Page GitHub fetches for busy review queues and PRs
    Today: at most 50 PRs per board query and 100 review threads per PR.
    From reading the queries: comments, reviews and threads take the first 100, and each thread its first 50 comments, so on a long PR
    the newest are the ones lost. Board cards count open threads among the first 50 only. Nothing tells the user when a list is cut short.
    Plan: follow pageInfo cursors with a sane ceiling; say so on screen if the ceiling is hit. A failed later page must not look like a full list.
    Not seen on the board = treated as gone? Check what automatic moves and notifications do when a PR drops out of a cut-off list.
- [ ] **T-008** Split up pr-tour's src/app.rs and share the Claude-run loop
    app.rs is 4,266 lines; main.rs repeats the same event loop in several commands. No behaviour change.
- [ ] **T-009** Preview image files changed in a PR diff
- [ ] **T-010** Open the PR when its macOS notification is clicked
    Notifications go through osascript today, so this likely needs another way to send them.

## In Progress

- [ ] **T-001** Get a clean pr-tour build and test run
    Run cargo build --release and cargo test (toolchain is in ~/.cargo/bin, not on PATH). Record failures as cards.
    Then propose Build, Test and Run buttons.
- [ ] **T-006** Add CI, CLAUDE.md and license metadata to pr-tour
    CI builds and tests on macOS. Cargo.toml should state the license in LICENSE (GPL v3).
    CI is in scope: pr-tour is meant as a standalone tool for others (confirmed 2026-12-22).
    Written: CLAUDE.md and .github/workflows/ci.yml. Left: license field in Cargo.toml (after T-001's run ends),
    and a first CI run on GitHub, which needs a push.
- [ ] **T-002** Close write and exec gaps in pr-tour's read-only gate
    src/gate.rs appears (from reading, not yet tested) to allow: gh api with -ftitle=x, rg --pre <cmd>, git grep -O<cmd>, git diff "--output=x".
    Done when each is denied and covered by a test, and ordinary read commands still pass.
    New gate and tests written and passing in a scratch crate ($TMPDIR/prtour-gate/new-gate.rs).
    Left: copy it to src/gate.rs once T-001's run ends, run the full suite, commit, then push (approved as cards finish).
- [ ] **T-003** Save pending PR comments and question threads to disk
    Closing the window currently discards them.
    Design: a new module saves one file per PR (not per commit, so T-004 can reuse it) under ~/.local/state/pr-tour/reviews/.
    Saved: pending comments, summary, verdict, dismissed suggestions, question threads with their session and working directory, head commit.
    Each line comment also keeps its line's text; a comment on a stop keeps the stop's title, since stop numbers change on rebuild.
    Write after every change via a temporary file and rename. A question cut off mid-answer comes back marked unanswered.
    If the PR has moved on, keep and show the saved comments; never drop them or post them on a wrong line.
    Fix with it: submit_review clears all pending comments on success, including any added while it was posting.
    Module written and passing 3 tests in a scratch crate ($TMPDIR/prtour-pending/src/pending.rs).
    Left: add it as src/pending.rs after T-002 lands, then connect it to src/app.rs with UI tests.

## Review

## Done

- [x] **T-005** Fix the pr-tour README for a standalone repo
    Added install steps and license, removed quick-setup.sh and the stale limit, corrected what pr-tour writes to GitHub, completed the file table.
