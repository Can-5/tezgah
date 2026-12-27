# Architecture

```
crates/core   find projects -> read git, measure folders -> Project
              remove(path, roots): checks everything again, then deletes
src-tauri     settings file, commands, "found" events
ui            SolidJS. Texts in text.ts, state in store.ts
```

## Choices

| Choice | Rejected | Reason |
| --- | --- | --- |
| Tauri 2 | egui, GTK 4 | Turkish text, long lists and accessibility come for free. The package is 3.5 MB |
| The `git` program | gix, libgit2 | Same answers as the user sees in the terminal, including new repository formats. Costs about ten process starts per project |
| Suggest commands | Push from the app | Pushing needs accounts and can publish secrets. The user should see it happen |
| Delete for good | Trash | Moving 50 GB to the trash frees nothing |
| Scan on demand | Watch the disk | A full scan takes seconds, so nothing has to run in the background |

## What counts as a project

A folder with `.git` or a file such as `Cargo.toml` or `package.json`, up to five levels below a chosen folder. A folder with at least two repositories in it is treated as a container, and is listed itself only when it has a repository. Hidden folders and links are not followed.

A folder without its own repository may still be tracked by one further up. Then its state is read from there, limited to its own files. If the outer repository tracks nothing in it, the folder counts as having no git.

## Risk

| Risk | When |
| --- | --- |
| No copy | No git, or no remote |
| Not pushed | A commit on any branch or on a detached head that no remote branch has, or a stash |
| Not committed | Only changed or new files |
| Unreadable | Git failed, for example because someone else owns the folder |
| Safe | None of these |

## Reading untrusted repositories

Git can run programs named in a repository's configuration. `core.fsmonitor` and hooks are switched off, optional locks too, so a scan does not even refresh the index. Content filters (`filter.*.clean`) can still run during `git status` if the repository's own `.git/config` defines them; a clone never brings that file along. Tokens are cut out of remote addresses before they reach the window.

## Measuring leftovers

Sizes are disk blocks. A file with several names counts once, and not at all if one of the names lies outside the folder, as with pnpm's store. Btrfs shows compressed sizes to root only, and copy-on-write clones are not noticed. So the window says when a disk compresses files: on one such disk, 142 GB of leftovers freed 48 GB.

Nothing below `dist`, `out`, `bin`, `usr`, `site-packages` or `squashfs-root` counts as a leftover. Version 0.1.0 lacked this rule and offered the `node_modules` of a packed Electron application.

## Figures

Fedora 45, 16 threads, Btrfs on NVMe, files already in the cache: 59 projects with 139 GB of leftovers in 2.6 s.
