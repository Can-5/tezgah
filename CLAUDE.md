# Tezgâh

Desktop app: which projects exist only on this disk, and which build leftovers can go. Rust core, Tauri 2, SolidJS. Read `docs/ARCHITECTURE.md` first.

## Commands
- Rust: `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo fmt --check`, `cargo deny check`
- Interface: `pnpm --dir ui check`, `pnpm --dir ui test` (browser with a stand-in for Rust; `node tests/ui.mjs <folder>` also saves pictures)
- Look at real folders: `cargo run --release -p tezgah-core --example scan <folder>` (read-only)
- App: `cargo tauri dev`, `tools/package.sh --bundles rpm`

## Rules
- Deleting is the dangerous part. A new kind of leftover needs proof beyond its name, and a test. Never add `dist`, `out` or `bin`.
- `remove` trusts nothing from the window or an earlier scan.
- Never write to a repository, use the network, or run anything that a repository's configuration names.
- Suggested commands must be safe to paste: quote every file name, keep repositories private.
- Test deleting only in temporary folders.
- Every text exists in Turkish and English in `ui/src/text.ts`.
- Screenshots use the invented projects from `ui/tests/ui.mjs`, never real ones.
