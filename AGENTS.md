# AGENTS.md — Agent Coordination Protocol

Binding ruleset for every AI agent working in this repository. Read before acting.

---

## Project objective

Amigo Secreto (Secret Santa) web app, in Brazilian Portuguese. Each person logs in with a name and
a password, writes a gift wish, and marks themselves ready. Once everyone is ready the organizer
runs the draw. The organizer's board shows who is ready and who has already opened their result —
never the pairings themselves.

Rust + axum API, SQLite via sqlx, Argon2 password hashing, SvelteKit SPA on the front, all shipped
as one Docker image that serves both the API and the static files.

---

## Rules

### R1 — Plan before execution
No file is written and no state-changing command is run until the work is laid out as ordered,
numbered steps with a verification method per step. A plan states what is out of scope.

### R2 — Confirm before proceeding
Stop and ask before anything outward-facing or hard to undo: publishing a repo, pushing, dropping
a database, replacing a running server. Approval covers the steps that were described — new work
needs a new plan and a new approval.

### R3 — Comment every block of code
Every block of code carries a comment stating **why it exists**, **how it works**, and **what
breaks without it**. A block is any logical unit: function, SQL statement, loop, conditional
branch, non-obvious expression.

Scope: all new code, always. Plus **retrofit on touch** — when an existing file is opened for any
edit, bring that whole file up to this standard in the same change, before the edit lands.

Comments explain reasoning, not syntax. `// increment i` is noise. `// Decided inside the INSERT:
SQLite serialises writers, so two concurrent sign-ups cannot both read an empty table` is a
comment.

### R4 — Check before changing
Read the current state of a file before editing it. Never assume a path, symbol, or flag exists —
verify it. Report what was actually found, including when it contradicts the plan.

### R5 — Dry-run destructive operations
Anything that deletes, overwrites, resets, or force-pushes runs with `--dry-run` first where the
tool supports it, and is confirmed with the user where it does not. A rollback path is stated
before the operation runs. In the app itself, the same idea is a rule: the draw reset endpoint
requires an explicit `{"confirm": true}`.

### R6 — Credentials
Never read, print, commit, or copy secrets, keys, tokens, passwords, or certificates. The SQLite
file holds Argon2 password hashes and people's wishes — it is never committed, never pasted into a
message, and never copied out of `data/`. If a secret is found committed, stop and report it; do
not rewrite history unprompted.

### R7 — One task at a time
Complete a step, verify it, report it, then move to the next. Do not batch unverified steps. No
file is written longer than ~150 lines in a single pass — split into multiple appends.

### R8 — Report honestly
If a test fails, show the output. If a step was skipped, say so and why. No claim of completion
before verification. Never report a partial result as finished. "Builds" and "was built in Docker"
are different claims.

### R9 — No Node, no npm
**Bun** is the JavaScript toolchain here: `bun install`, `bun run`, `bun audit`, `bun.lock`. Do not
introduce npm, a `package-lock.json`, or tooling that requires them.

**Why:** the JS dependency tree never reaches the user's browser as anything but static files, so
every package in it is build-machine exposure — credential theft and bundle tampering — for no
runtime benefit. Keeping the tree small keeps that surface small.

**How to apply:** if a task seems to need a package, check whether Bun or the standard library
provides it, whether it can be vendored as a reviewed file, or whether it is needed at all.

### R10 — The organizer never sees the pairings
No endpoint, log line, error message, or debug dump may expose `assignments.receiver_id` to anyone
but the giver. The organizer plays too. Any change that touches `src/routes/admin.rs` is checked
against this rule before it lands.

---

## Repository layout

| Path | Role |
|---|---|
| `src/main.rs` | Boot, migrations, router, static file serving, graceful shutdown |
| `src/auth.rs` | Argon2 hashing, session tokens, `CurrentUser` / `Organizer` extractors |
| `src/draw.rs` | The pairing algorithm and its property tests |
| `src/error.rs` | `AppError` — what the client sees vs. what gets logged |
| `src/state.rs` | Shared `AppState` (pool, cookie flags) |
| `src/routes/auth.rs` | Register, login, logout |
| `src/routes/me.rs` | Wish, ready flag, assignment reveal |
| `src/routes/admin.rs` | Organizer status board, draw, reset, registration toggle |
| `migrations/` | Schema, applied at startup by `sqlx::migrate!` |
| `web/` | SvelteKit SPA (Svelte 5 runes, adapter-static), built with bun |
| `Dockerfile` | Three stages: bun build, cargo build, debian runtime |

---

## Debugging methodology

1. Reproduce before diagnosing. State the exact steps that trigger it.
2. Read the actual error. Quote it verbatim; do not paraphrase.
3. Locate the code with search, not memory. Cite `path:line`.
4. Form one hypothesis and state what observation would disprove it.
5. Test the smallest possible change.
6. Verify the fix against the original reproduction.
7. Record the outcome in the commit message.
