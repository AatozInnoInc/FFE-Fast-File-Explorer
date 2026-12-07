Status legend: `planned` · `in progress` · `done` · `deferred`

---

# Roadmap

## v1 — Native, fast browsing of local NTFS SSD volumes

The smallest slice that delivers real value: open, navigate, and scroll local folders — including very large ones — faster than Windows 11 Explorer, with per-volume isolation guaranteed from day one so no drive or network location can ever block the UI. "Done" means a folder of 100k+ files opens and scrolls without perceptible stutter, verified against the performance budgets in `docs/ARCHITECTURE.md`.

- [x] Rust core engine crate: `FindFirstFileEx` enumeration streaming `FileEntry` batches (`fx-core`) — `done`
- [x] In-memory listing cache (cache-hit short-circuit; eviction `TODO — define`) — `done`
- [x] Per-volume isolated workers with cancellation tokens — no shared threads or blocking calls across volumes — `done`
- [x] Network/non-local enumeration timeout in the core (default 2 s, configurable). The caller polls `Listing::try_recv` and is not blocked during the wait — `done`
- [x] "Network" tree node: lazy, collapsed by default, never eagerly enumerated (`list_shell`; `Shell::browse_network` on expand) — `done`
- [x] In-process call surface the Win32 shell uses to reach `fx-core` (`shell`: open, poll, cancel; no IPC) — `done`
- [x] Win32 shell: `SysListView32` in virtual/owner-data mode wired to the core (`list_shell`, one directory) — `done`
- [x] `SysTreeView32` folder tree, same virtualized data pattern (`list_shell`; children on expand; selection lists that folder) — `done`
- [x] Basic navigation: address bar, back/forward, keyboard nav (`list_shell`) — `done`
- [x] Icon caching by file extension (avoid per-file `SHGetFileInfo` calls; `list_shell` small image list) — `done`
- [x] CI: unit tests for the core engine, `rustfmt`, and `clippy` gate on merge — `done`

## v1.5 — Visual polish and safety nets

Refinements and gaps that follow naturally from v1.

- [x] Direct2D/DirectWrite owner-draw for custom columns (Size and Date modified; Name stays native) — `done`
- [x] Async thumbnail generation on a background worker pool (`min(4, logical cores)`; visible image rows; unbounded cache, eviction `TODO — define`) — `done`
- [x] Minimal native context menu (copy/cut/paste/rename/delete/properties). "More options" is shown and does not load an in-process shell extension — `done`
- [x] More options runs in the watchdog-supervised `menu_host` process and returns no verbs. The helper does not load a shell extension. Thumbnail pixels stay on the in-process pool; third-party thumbnail providers are not loaded — `done`
- [x] Local crash dump on panic (text file, and a minidump on Windows). No network sink — `done`
- [x] Settings surface for the network timeout (default 2 s, network volumes only, no auto-retry). A missing file stays missing — `done`

## v2 — Power-user speed features

The next substantial capability step.

- [x] In-memory filename index with a scripted change journal. It does not read the MFT or the USN journal. Eviction is `TODO — define` — `done`
- [x] Ranked filename search by case-insensitive match quality, local records only. Frecency is not applied; that default is still an open question — `done`
- [x] Search-as-you-type over names this window has already listed on local volumes. The keystroke stores text; the timer ranks. An empty or whitespace query restores the directory listing. Frecency is not applied. The index does not drop names that later disappear — `done`
- [x] Dual-pane browsing. Both panes start at the same path. Left is active. Other and F6 switch focus and do not change paths. Each pane uses the shell cache-hit and VolumeBusy rules. Tabs are not included — `done`
- [x] Tabs. Each pane has its own tab strip. A new tab copies that pane's path. Choosing a tab lists it through the shell cache-hit and VolumeBusy rules and does not change the other pane. There is no third list — `done`
- [x] Per-tab Back and Forward. Switching tabs does not push history. A new tab starts with no Back. Closing a tab drops that stack — `done`
- [x] Alt+D focuses the address bar and selects its text. Alt+Left and Alt+Right stay Back and Forward — `done`
- [x] Customize every keyboard shortcut. Built-in chords stay until the user changes them. A missing `rapid-explorer-shortcuts.txt` stays missing. Storing the builtin map removes the file. A chord needs Ctrl or Alt unless its key is F1 to F24. An unreadable file is logged and the builtin chords are used. Enter in the address bar is not a customizable chord (`done`)
- [x] A timed-out pane shows "Not responding" on its own label. A busy volume does not. A finished listing clears it. There is no auto-retry (`done`)
- [x] Alt+Up opens the parent directory of the active pane. Plain Up stays list navigation. Drive roots and UNC share roots stay put. The parent comes from the path text (`done`)
- [x] Column headers sort the rows already listed by name, size, or date modified. Equal keys keep their order. The header shows the sort arrow. Selected files stay selected when rows reorder. An unchanged cache hit does not repaint. Search hits are not sorted (`done`)
- [x] A tree child whose path text repeats the node or an ancestor is not inserted. Reparse targets are not followed, so a junction back to an ancestor under another name is not caught yet (`done`)
- [x] A reparse point draws a small square on its name icon in the system highlight color. Search hits do not. There is no shell overlay (`done`)
- [x] Ctrl+Shift+T reopens the most recently closed tab in that pane, starting on that path with no Back. The closed-tab stack keeps the 25 most recent paths per pane and drops the oldest (`done`)

## Future / parking lot

Ideas worth keeping but not yet scheduled. No commitment implied.

- Cloud-sync placeholder file support (Cloud Files API / CfAPI integration).
- Scripting/plugin extensibility system, Directory Opus-style.
- Automated UI regression test suite (e.g., WinAppDriver-based).
- Full-text content search — status not yet decided; see Open design questions in `docs/ARCHITECTURE.md`.

## Notes

`fx-core` enumerates directories, caches finished listings, and exposes an in-process `shell` module (open, poll, cancel) as of 2026-10-19. `list_shell` shows a directory in a virtual `SysListView32` and a `SysTreeView32` of child folders as of 2026-10-21. As of 2026-10-23, choosing a tree folder, the address bar, Back, and Forward list that directory, painted rows use a small icon cached by extension, Size and Date modified are DirectWrite cells, a visible image row requests a thumbnail on a background pool, a Network node stays collapsed until the user expands it, and the list has a native context menu (Copy, Cut, Paste, Rename, Delete, Properties). More options asks `menu_host`, which returns no verbs and does not load a shell extension. A panic writes a local dump and does not open a socket. The network timeout is stored beside the executable, defaults to 2 seconds, applies only to network volumes, and is not retried. A filename index stores path records in memory and applies a scripted journal. It does not read the disk. Search ranks stored names by match quality. An empty query matches nothing. Frecency is not applied. A search box stores typed text and does not rank on the keystroke. The timer copies settled local listings into the index and then ranks those names. An empty or whitespace query leaves the directory listing in place. Names that later disappear stay in the index. Two lists start at that same path. The left list is active. Other and F6 switch the active list and do not change either path. Each list opens through the same shell rules: a cache hit paints before poll, and a busy volume stays pending instead of blocking. Search rows are drawn in the active list. Each pane has tabs. A new tab copies that pane's path. Choosing a tab lists that path in that pane only, through the same shell rules. The other pane stays as it is. Cache eviction is `TODO — define`. SSD budget numbers are not measured. Confirmed during design discussion: SSD-only target (HDD support explicitly out of scope), active-use memory ceiling raised from an initial 50 MB draft to 512 MB (idle stays at 80 MB as the meaningful tripwire), cold-enumeration budget tightened from 2 s to 1 s given the SSD-only scope, and a hard requirement that no volume — network or otherwise — may ever block the UI, enforced via per-volume worker isolation plus a 2 s configurable timeout. Three items remain open (auto-retry behavior on timeout, whether full-text search is in scope, and whether frecency ranking is the default) — see `docs/ARCHITECTURE.md` Open design questions.
