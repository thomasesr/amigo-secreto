# CLAUDE.md — Instructions for Claude Code

## Response guidelines
See `AGENTS.md` for the binding ruleset. It applies to every agent, this one included.

## Project at a glance
Amigo Secreto web app in pt-BR: Rust (axum) + SQLite + Argon2 behind a SvelteKit SPA, shipped as a
single Docker image. UI text and user-facing API error messages are written in Brazilian
Portuguese; code, comments, and commit messages are in English.

## Security approach
1. Check the current state before making changes.
2. Test in a scratch database first — never against `data/amigo.db`.
3. Use `--dry-run` for destructive operations; the app's own reset endpoint requires
   `{"confirm": true}` for the same reason.
4. State a rollback path before running anything irreversible.
5. Never print, commit, or copy password hashes, session tokens, or the SQLite file.

## Invariants worth re-reading before you change them
- The first account created is the only organizer. Decided inside the `INSERT` in
  `src/routes/auth.rs` and backed by the partial unique index in
  `migrations/0002_single_organizer.sql`.
- The draw builds one cycle over shuffled participants: no self-draws, no mutual pairs. It refuses
  to run below `draw::MIN_PARTICIPANTS` (3), since two people can only be paired mutually.
- The organizer never sees the pairings (`AGENTS.md`, R10).
- Wishes freeze and registration closes the moment the draw runs.

## Commands
```bash
cargo test                 # includes the draw's property tests
cargo run                  # API on :8080, expects web/build to exist
cd web && bun run dev      # UI on :5173, proxies /api to :8080
docker compose up --build  # full image
```

## Debugging methodology
See `AGENTS.md`.
