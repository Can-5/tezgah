# Tezgâh

**If this disk failed today, which projects would you lose?** Tezgâh looks at the folder where you keep your projects and answers that. It also finds the build leftovers that fill the disk, and removes the ones you pick.

![Tezgâh with a list of projects sorted by risk](docs/tezgah.png)

- **Risk.** Projects without git, without a remote, with commits that no remote has, with stashes, or with changes outside a commit. A remote folder on the same disk is no copy. Submodules and nested repositories are looked at too.
- **What to do.** Commands to copy for each project. They create private repositories, and first add leftovers and password files to `.gitignore`.
- **Leftovers.** `target`, `node_modules`, `.venv`, `.next`, `__pycache__` and others, with their size. On a disk that compresses files, such as Btrfs on Fedora, less space comes free than that.
- **Backup.** Copies projects to a USB drive, an external disk or a network folder, without an account. Each becomes one `.tar.zst` file with its history and the files git ignores, and is read back to check it. A project counts as backed up until something in it changes. The copy is not encrypted.
- **Ignored files.** What git ignores never reaches a remote. Tezgâh lists it, so that "safe" does not hide a forgotten `.env`.
- **Shared caches.** The download caches of cargo, npm, pip, uv, Go, Gradle and Yarn.
- After cleaning up it says how much space really came free on the disk (Linux and macOS).
- Turkish and English, light and dark, usable from the keyboard: `/` search, arrows move, `F5` scans again, `Esc` goes back.

No account, no telemetry, no network code. It only knows what your last `git fetch` or `git push` learned.

## What it will not do

Tezgâh never changes a repository. It deletes only what you tick. Shared caches must lie in their usual place, look like what their tool makes, and not be in use. Everything else goes only if the folder

- can be made again, which something beside it must prove (`target` needs a `Cargo.toml`, for example),
- lies in a folder you chose and is not reached through a link,
- holds no file that git tracks, and no repository or worktree of its own,
- is not in use by a build or another program.

These checks run again at the moment of deleting. Deleted leftovers do not go to the trash. `dist`, `out` and `bin` are never offered, because people keep finished releases there, and nothing inside them is offered either.

It refuses to back up to the disk that the project is on, also when that disk hides behind a second partition, an encrypted folder or a disk image (on Linux; macOS and Windows only tell volumes apart). It cannot know whether a drive that is not plugged in still holds the copy.

## Build (Linux)

Needs Rust, Node with pnpm, git, and the WebKitGTK 4.1 development package.

```sh
cargo install tauri-cli --version "^2" --locked
pnpm --dir ui install --ignore-workspace
tools/package.sh --bundles rpm    # or deb
```

Tested on Fedora 45 only. The design is in [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md).

## License

MIT. The Archivo typeface is under the SIL Open Font License.
