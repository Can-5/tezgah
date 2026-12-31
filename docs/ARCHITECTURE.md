# Architecture

```
crates/core   find projects -> read git, measure folders -> Project
              remove(path, roots): checks everything again, then deletes
              remove_shared(home, tool): the same for a cache that all projects share
              backup(project, roots, target): packs, reads back, renames
src-tauri     settings file, commands, "found" events
ui            SolidJS. Texts in text.ts, state in store.ts
```

## Choices

| Choice | Rejected | Reason |
| --- | --- | --- |
| Tauri 2 | egui, GTK 4 | Turkish text, long lists and accessibility come for free. The package is 3.5 MB |
| The `git` program | gix, libgit2 | Same answers as the user sees in the terminal, including new repository formats. Costs about ten process starts per project |
| Suggest commands | Push from the app | Pushing needs accounts and can publish secrets. The user should see it happen |
| One archive per project | A mirror of the folders | Keeps links and rights on USB drives that know neither, and can be checked as a whole |
| Delete for good | Trash | Moving 50 GB to the trash frees nothing |
| Scan on demand | Watch the disk | A full scan takes seconds, so nothing has to run in the background |

## What counts as a project

A folder with `.git` or a file such as `Cargo.toml` or `package.json`, up to five levels below a chosen folder. A folder with at least two repositories in it is treated as a container, and is listed itself only when it has a repository. Hidden folders and links are not followed.

A folder without its own repository may still be tracked by one further up. Then its state is read from there, limited to its own files. If the outer repository tracks nothing in it, the folder counts as having no git.

## Risk

| Risk | When |
| --- | --- |
| No copy | No git, no remote, or only remotes that are folders on the same disk |
| Not pushed | A commit on any branch or on a detached head that no remote branch has, or that was made here and only a tag reaches, or a stash |
| Not committed | Only changed or new files, also those that git was told to overlook (`skip-worktree`, `assume-unchanged`) |
| Unreadable | Git failed, for example because someone else owns the folder |
| Backed up | One of the above, but nothing changed since a copy on another disk |
| Safe | None of these |

A project takes the worst risk of the repositories inside it, such as submodules.

"Safe" is about what git tracks. Ignored files that are no leftovers are listed beside it and named in the summary.

## Backups

A project is copied with exactly what its row counts: no leftovers, no other projects inside it. The backup and the scan use the same walk (`scan::survey`), so a tracked `build` folder is work to both. The walk also yields one number made of the name, size and dates of every file and of git's logs and branches. As long as it is the same as when copying began and the archive has its size, the project counts as backed up. A project whose history lies elsewhere, as in a larger repository, a worktree or a shared clone, never counts as backed up while it has commits of its own, because they are not in the copy.

The copy is written beside its final name, with a checksum, for the owner only. It is read back completely before it gets its name. An earlier copy is never written over.

On Linux "another disk" follows partitions, encryption, RAID and disk images down to the hardware. Memory, and anything that cannot be placed, does not count.

## Reading untrusted repositories

Git can run programs named in a repository's configuration. `core.fsmonitor` and hooks are switched off, optional locks too, so a scan does not even refresh the index. Signatures are not checked, because that starts `gpg.program`. Content filters (`filter.*.clean`) can still run during `git status` if the repository's own `.git/config` defines them; a clone never brings that file along. Tokens are cut out of remote addresses before they reach the window.

## What is a leftover

The name and a proof: a `Cargo.toml` beside `target`, only compiled files in `__pycache__`, the tag file in the other Python caches. A folder that holds a file git tracks, a repository or a worktree is work, whatever its name. Nothing is deleted while another disk is mounted inside.

## Measuring leftovers

Sizes are disk blocks. A file with several names counts once, and not at all if one of the names lies outside the folder, as with pnpm's store. Btrfs shows compressed sizes to root only, and copy-on-write clones are not noticed. So the window says when a disk compresses files: on one such disk, 142 GB of leftovers freed 48 GB.

Nothing below `dist`, `out`, `bin`, `usr`, `site-packages` or `squashfs-root` counts as a leftover. Version 0.1.0 lacked this rule and offered the `node_modules` of a packed Electron application.

## Shared caches

Each has one fixed place, so the window sends the name of the tool and never a path. A cache moved with an environment variable is not found.

## Figures

Fedora 45, 16 threads, Btrfs on NVMe, files already in the cache: 59 projects with 139 GB of leftovers in 2.6 s.
