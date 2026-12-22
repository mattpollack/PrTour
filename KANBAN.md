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
    Since T-003 the new tour's overview lists earlier unposted comments read-only. Add buttons there to move them into this review or discard them.
    Match by the saved line text. The old tour may still be open: moving must take the comments out of it, so they cannot be posted twice.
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


## Review

## Done

- [x] **T-005** Fix the pr-tour README for a standalone repo
    Added install steps and license, removed quick-setup.sh and the stale limit, corrected what pr-tour writes to GitHub, completed the file table.
- [x] **T-001** Get a clean pr-tour build and test run
    Release build and all 86 tests passed on the imported code. Build, Test and Run buttons proposed.
- [x] **T-002** Close write and exec gaps in pr-tour's read-only gate
    The old gate allowed 30 of 33 unsafe command forms in the new test; all 33 are now denied and 16 ordinary reads still pass.
- [x] **T-006** Add CI, CLAUDE.md and license metadata to pr-tour
    First CI run on GitHub was green (6 minutes).
- [x] **T-003** Save pending PR comments and question threads to disk
    One file per PR and commit in src/pending.rs, restored on reopening. Also fixed: comments written while a review was posting were erased.
