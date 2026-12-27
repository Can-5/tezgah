# Tezgâh

**If this disk failed today, which projects would you lose?** Tezgâh looks at the folder where you keep your projects and answers that. It also finds the build leftovers that fill the disk, and removes the ones you pick.

![Tezgâh with a list of projects sorted by risk](docs/tezgah.png)

- **Risk.** Projects without git, without a remote, with commits on any branch that no remote has, with stashes, or with changes outside a commit.
- **What to do.** Commands to copy for each project. They create private repositories, and first add leftovers and password files to `.gitignore`.
- **Leftovers.** `target`, `node_modules`, `.venv`, `.next`, `__pycache__` and others, with their size. On a disk that compresses files, such as Btrfs on Fedora, less space comes free than that.
- Turkish and English, light and dark, usable from the keyboard: `/` search, arrows move, `F5` scans again, `Esc` goes back.

No account, no telemetry, no network code. It only knows what your last `git fetch` or `git push` learned.

## What it will not do

Tezgâh never changes a repository. It deletes only what you tick, and only if the folder

- can be made again, which something beside it must prove (`target` needs a `Cargo.toml`, for example),
- lies in a folder you chose and is not reached through a link,
- holds no file that git tracks,
- is not in use by a build or another program.

These checks run again at the moment of deleting. Deleted leftovers do not go to the trash. `dist`, `out` and `bin` are never offered, because people keep finished releases there, and nothing inside them is offered either.

Files that git ignores have no copy on the remote either. Tezgâh does not warn about them yet, apart from counting their size as your work.

## Build (Linux)

Needs Rust, Node with pnpm, git, and the WebKitGTK 4.1 development package.

```sh
cargo install tauri-cli --version "^2" --locked
pnpm --dir ui install --ignore-workspace
tools/package.sh rpm    # or deb
```

Tested on Fedora 45 only. The design is in [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md).

## License

MIT. The Archivo typeface is under the SIL Open Font License.
