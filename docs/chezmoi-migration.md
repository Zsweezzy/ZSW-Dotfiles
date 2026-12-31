# Chezmoi migration plan

Status: **executed 2026-12-26** — `feature/chezmoi` converts the repo, the
live `$HOME` was cut over with `chezmoi apply`, and `ZSW-CachyOSRebuild` was
updated separately. Chezmoi v2.75.0 is installed (`extra/chezmoi`). This
document records the target design, the file mapping, and the steps taken.

## Implementation notes

- `feature/freegames-plasmoid` was merged first (PR #12).
- `tokyonight/extras/` was deleted; `nord/` was retired with the theme folders.
- `common/obs-twitch-dock` / `common/obs-studio` build junk was removed and
  purged from history with `git filter-repo` (backup bundle kept at
  `/tmp/opencode/zsw-dotfiles-pre-filter.bundle`); rewritten branches and tags
  were force-pushed.
- Live drift adopted as canonical: fish (`00-xdg.fish`, live `bun.fish`),
  `nvim/lazy-lock.json`, live KDE/plasma/GTKRC runtime files. Quickshell kept
  the repo copy instead: the live QML was older (still referenced the deleted
  `notify-icons.py`) while the repo had moved to the Rust `notify-icons` app.
- Missing mapped targets adopted from repo-present content: `alacritty`
  (from `monochrome/`), Flatpak `mpv`, live `.gtkrc-2.0`. `oh-my-posh` was
  dropped (no source in either theme and absent live). Empty
  `plasma/wallpapers` was skipped.
- Theme-generated paths are excluded via `home/.chezmoiignore`; hybrid
  Spicetify files remain managed seeds.
- `~/.config/nvim/lazy-lock.json` was later dropped from chezmoi: lazy.nvim
  rewrites it on plugin updates. The NixOS repo keeps its own copy for its
  rsync activation.
- Theme system restored into `ZSW-CachyOSRebuild` selectively from `c902aec^`
  (without the unrelated `MrCode`/live-capture changes in `c902aec`):
  `~/.config/themes`, `~/.local/lib/theme`, `~/.local/share/themes`, and
  `~/.local/bin/theme` (current XDG-aware version) are tracked and captured in
  `manifest/home-paths.txt`, so fresh restores can regenerate the excluded
  theme outputs. The starship template matches the live wedge format and uses
  `$version` instead of a hard-coded Node package version.
- Replaced the old `apply.sh` build step with
  `home/run_onchange_after_zsw-build-apps.sh.tmpl`; `apply.sh` is now a thin
  `chezmoi --source "$REPO" apply` shim.

## Goal

Make this repo the chezmoi source repository:

- `~/.config/chezmoi/chezmoi.toml` sets `sourceDir = ~/projects/ZSW-Dotfiles`.
- `.chezmoiroot` at the repo root contains `home`; the chezmoi source state
  lives in `home/` (`home/dot_config/...`, `home/dot_local/...`).
- Repo meta (`README.md`, `AGENTS.md`, `docs/`, `archive/`, `apps/`,
  `tools/`) stays outside the source state, so chezmoi never treats it as
  dotfiles.
- `tokyonight/`, `monochrome/`, `common/`, `components.sh`, `backup.sh` and
  `apply.sh` are retired. `apply.sh` remains as a thin `chezmoi apply` shim
  so `ZSW-CachyOSRebuild/bootstrap.sh` keeps working until it is updated.

## Findings from the current repo

- Working state: on `feature/freegames-plasmoid` (3 commits on top of `main`,
  in sync with its remote), clean tree.
- 4 250 tracked files; working tree 722 MB, `.git` 241 MB.
- **636 MB of build artifacts are tracked** under `common/obs-twitch-dock/`
  (2 327 files: `rust/target/`, `build/`). `common/obs-studio/` is an ignored
  working-tree leftover. This junk must be removed before migrating.
- `tokyonight/` (815 files excluding `extras/`) and `monochrome/` (812 files)
  are almost identical:
  - only 3 shared paths differ: `kde/kdeglobals`, `kde/kwinrulesrc`,
    `plasma/plasma-org.kde.plasma.desktop-appletsrc` — and those diffs are
    layout/sort noise, not theme colours;
  - `monochrome` only adds `alacritty/alacritty.toml`;
  - `tokyonight` only adds `mpv/` and a non-tracked empty
    `plasma/wallpapers/`;
  - `tokyonight/extras/` is an archive (99 files) nothing applies.
  - Theme colours are **not** stored per theme folder: `theme`
    (`~/.local/bin/theme`, owned by ZSW-CachyOSRebuild) renders them from
    `~/.config/themes/<slug>/theme.conf` and `~/.local/lib/theme/templates`
    into live config files.
- `~/.local/bin/theme` mutates live files. Paths inside this repo's scope:
  - fully generated: `kitty/current-theme.conf`, `fastfetch/config.jsonc`,
    `colorschemes/*.colors`, `quickshell/ZSW-Quickshell/Tokyonight
    lite/ThemeColors.qml`, `nvim/lua/plugins/theme.lua` (wallpaper themes),
    and the whole `gtk-3.0` / `gtk-4.0` directories (`gtk.css`,
    `gtk-dark.css`, `colors.css`, `assets/`, `settings.ini`);
  - mutated in place: `spicetify/config-xpui.ini` (`color_scheme` line) and
    `spicetify/config/Themes/text/color.ini` (appends `[Zsweezzy]` block).
  - Outside this repo, `theme` also writes
    `~/.config/{btop/themes/theme.theme,btop/btop.conf,starship.toml,rofi/config.rasi}`
    and `~/.local/share/rofi/themes/theme.rasi` (owned by
    ZSW-CachyOSRebuild/home) plus `~/.config/hypr/hyprlock.conf`.
- The theme system itself is **not captured in ZSW-CachyOSRebuild**: 0 files
  tracked under `home/.local/lib/theme` and no `home/.config/themes`. On this
  machine `~/.config/themes` and `~/.local/lib/theme` are also missing, and
  `theme` is not on `$PATH` (only the repo copy exists). A fresh restore
  therefore cannot regenerate the generated files above until the theme
  system is restored from somewhere.
- Live `$HOME` drift vs the repo:
  - `fish`: live has `conf.d/00-xdg.fish` and lacks `conf.d/rustup.fish`;
    `completions/bun.fish` and `fish_variables` differ;
  - `quickshell/ZSW-Quickshell`: 6 differing/missing paths, including live
    `Tokyonight lite/scripts/notify-icons{,.py}` (generated by `apply.sh`);
  - `gtk-3.0` / `gtk-4.0` CSS differ from the repo snapshot;
  - live is missing `~/.config/oh-my-posh`, `~/.config/alacritty`,
    `~/.gtkrc-2.0` and the Flatpak `mpv` path;
  - `components.sh` maps `oh-my-posh`, but neither theme folder has it.
- 20 tracked symlinks (16 in `gtk` — excluded; 2 in quickshell tests; 2 in
  `extras`). 90 executable files in `common/quickshell`. Eight live files
  are mode `0600` (`kde/ksplashrc`, `kde/kcmfonts`, `kde/kwinrulesrc`,
  `kde/kscreenlockerrc`, `plasma/plasmarc`, two `look-and-feel/*/defaults`).
- Managed files containing the hard-coded `/home/maxii` path:
  `fish/config.fish`, `kde/kscreenlockerrc`, `plasma/look-and-feel/{Black,jup}/contents/layouts/org.kde.plasma.desktop-layout.js`,
  `plasma/plasma-org.kde.plasma.desktop-appletsrc`, `plasma/plasmarc`,
  `spicetify/config/config-xpui.ini`. (`fish_variables`, `ThemeColors.qml`
  and `fastfetch/config.jsonc` also contain it but are generated/excluded.)
- `ZSW-CachyOSRebuild/home/` owns 419 tracked files (2.8 MB), mostly
  `.config/micro` (153), `.config/kate`, `.local/share`, `.config/systemd`,
  and hyperland/KDE config. It already excludes Dotfiles paths in
  `manifest/home-paths.txt`. `theme`-generated overlap there: 5 files noted
  above.

## Target source mapping (`home/` is the chezmoi source root)

Every row is `~/<target>` ← `repo/home/<source>`. Base content is the
`tokyonight` copy unless noted; `common/quickshell` replaces the theme copy.

| Live target | Source path under `home/` | Handling |
|---|---|---|
| `.config/oh-my-posh` | — | mapped in `components.sh` but absent from repo and live; drop or add separately |
| `.config/fastfetch` | `dot_config/fastfetch` | exclude generated `config.jsonc`; keep logo file |
| `.config/fish` | `dot_config/fish` | exclude runtime `fish_variables` |
| `.config/kitty` | `dot_config/kitty` | exclude generated `current-theme.conf` |
| `.config/alacritty` | `dot_config/alacritty` (optional) | only in `monochrome/`, absent live — add or archive |
| `.config/gtk-3.0`, `.config/gtk-4.0` | — (excluded) | generated by `theme`; do not manage |
| `.gtkrc-2.0` | `dot_gtkrc-2.0` (optional) | absent live; note `~/.config/gtk-2.0/gtkrc` is owned by nobody |
| `.config/nvim` | `dot_config/nvim` | exclude generated `lua/plugins/theme.lua` and runtime `lazy-lock.json` |
| `.var/app/io.mpv.Mpv/config/mpv` | `dot_var/app/io.mpv.Mpv/config/mpv` | Flatpak mpv; absent live (native `~/.config/mpv` stays in CachyOSRebuild) |
| `.spicetify/Themes` | `dot_spicetify/Themes` | from `tokyonight/spicetify/workspace/Themes` |
| `.spicetify/Extensions` | `dot_spicetify/Extensions` | from `tokyonight/spicetify/workspace/Extensions` |
| `.spicetify/CustomApps` | `dot_spicetify/CustomApps` | from `tokyonight/spicetify/workspace/CustomApps` |
| `.config/spicetify/Themes` | `dot_config/spicetify/Themes` | `text/color.ini` is mutated by `theme` (hybrid) |
| `.config/spicetify/config-xpui.ini` | `dot_config/spicetify/config-xpui.ini` | `theme` edits `color_scheme` (hybrid) |
| `.local/share/plasma/desktoptheme` | `dot_local/share/plasma/desktoptheme` | |
| `.local/share/plasma/look-and-feel` | `dot_local/share/plasma/look-and-feel` | |
| `.local/share/plasma/plasmoids` | `dot_local/share/plasma/plasmoids` | |
| `.local/share/plasma/wallpapers` | — | empty in current tree; `theme` creates wallpapers |
| `.local/share/color-schemes` | — (excluded) | `.colors` fully generated by `theme`; delete `Monochrome.colors.bak-theme-switcher` |
| `.local/share/aurorae` | `dot_local/share/aurorae` | |
| `.local/share/wallpapers` | `dot_local/share/wallpapers` | |
| `.local/share/icons/YAMIS/apps/scalable/cachy-launcher.svg` | `dot_local/share/icons/YAMIS/apps/scalable/cachy-launcher.svg` | single file |
| `.config/kdeglobals` | `dot_config/kdeglobals` | use live/current content, not the stale `monochrome` diff |
| `.config/kwinrc` | `dot_config/kwinrc` | |
| `.config/kwinrulesrc` | `dot_config/kwinrulesrc` | private mode (0600 live) |
| `.config/plasma-org.kde.plasma.desktop-appletsrc` | `dot_config/plasma-org.kde.plasma.desktop-appletsrc` | template `/home/maxii`; KDE rewrites it at runtime |
| `.config/plasmashellrc` | `dot_config/plasmashellrc` | |
| `.config/plasmarc` | `dot_config/plasmarc` | template `/home/maxii`; private |
| `.config/kscreenlockerrc` | `dot_config/kscreenlockerrc` | template `/home/maxii`; private |
| `.config/ksplashrc` | `dot_config/ksplashrc` | private |
| `.config/kcmfonts` | `dot_config/kcmfonts` | private |
| `.config/quickshell/ZSW-Quickshell` | `dot_config/quickshell/ZSW-Quickshell` | from `common/quickshell/ZSW-Quickshell`; exclude `Tokyonight lite/ThemeColors.qml` |

Repo files moved **outside** `home/`:

- `tokyonight/extras/` → `archive/extras/` (recommended) or delete.
- `nord/README.md` → archive or delete.
- `apps/notify-icons/` stays at `apps/`; replace the `apply.sh` build step
  with a chezmoi `run_onchange_*.sh.tmpl` script (or `tools/build-apps.sh`
  called by bootstrap) that builds and installs the binary into both
  quickshell scripts directories.
- `common/obs-twitch-dock/` and `common/obs-studio/` → delete (build junk).
- `components.sh`, `backup.sh` → delete; `apply.sh` → thin `chezmoi apply`
  shim.

### Template and permission conversion

- Replace literal `/home/maxii` with `{{ .chezmoi.homeDir }}` and rename
  those source files to `*.tmpl` (chezmoi templates). This also covers
  `~/.local/bin/theme`'s generated files if they ever become managed.
- Use `chezmoi add -D <staging-home>` for the bulk conversion instead of
  hand-written `git mv`; it derives `dot_`, `private_`, `executable_`,
  `symlink_` prefixes from the staged tree and preserves modes and symlinks.
- Add a `.chezmoiignore` (target-relative) listing every generated path so a
  later `chezmoi add ~/.config/kitty` cannot re-import it:
  `.config/kitty/current-theme.conf`, `.config/fastfetch/config.jsonc`,
  `.config/fish/fish_variables`, `.config/nvim/lua/plugins/theme.lua`,
  `.config/gtk-3.0`, `.config/gtk-4.0`, `.local/share/color-schemes`,
  `.config/quickshell/ZSW-Quickshell/*/ThemeColors.qml`,
  `.config/quickshell/ZSW-Quickshell/*/scripts/notify-icons*`.

### Theme switching after migration

The runtime `theme` script stays authoritative for palette files. The
hybrid spicetify files (`config-xpui.ini`, `color.ini`) remain in the source
state as seeds; after switching themes, run `chezmoi re-add` on them so the
next `chezmoi apply` does not revert the new `color_scheme` /
`[Zsweezzy]` block. All other theme output is excluded from chezmoi.

Excluded outputs only work if the theme system (`~/.config/themes` +
`~/.local/lib/theme` + `~/.local/bin/theme` + `~/.local/share/themes`) is
restorable. It is captured by `ZSW-CachyOSRebuild`; after `chezmoi apply`
run `theme set <slug>` if the generated outputs need regenerating.

## Phases

### Phase 0 — cleanup and decisions (branch only, no live changes)

1. Land or set aside `feature/freegames-plasmoid`, then branch from `main`
   (this plan is on `feature/chezmoi`).
2. Remove `common/obs-twitch-dock` build artifacts and the ignored
   `common/obs-studio` leftovers; extend `.gitignore` with
   `common/*/rust/target/` and `common/*/build/`.
3. Optional, separate decision: shrink history with `git filter-repo
   --path common/obs-twitch-dock --invert-paths` (force-push; coordinate
   with other clones). Plain deletion is enough for chezmoi.
4. Decide: archive or delete `extras/`; drop or adopt `oh-my-posh`,
   `alacritty`, `.gtkrc-2.0`; where to capture the theme system.

### Phase 1 — build the converted tree (still no live changes)

1. Add `.chezmoiroot` = `home`, `.chezmoiignore`.
2. Stage the desired `$HOME` in a temp directory by translating the
   `components.sh` map (`tokyonight/` + `common/quickshell/`), overlaying
   the live-drift choices (fish/quickshell/gtk) deliberately.
3. Run `chezmoi add -D <stage>` for every mapped target into `home/`;
   exclude generated files; convert `/home/maxii` files to `.tmpl`;
   `git rm` the old theme/common tree (git records renames).
4. Update `README.md` / `AGENTS.md`, add `tools/` and the `apply.sh` shim;
   run `bash -n` on remaining scripts.
5. Validate against a scratch destination:
   `chezmoi -S <worktree> --destination /tmp/zsw-verify apply -v`, then
   compare `/tmp/zsw-verify` with the legacy `apply.sh tokyonight` output
   using `rsync -anci --delete` — differences must be only the agreed
   exclusions.
6. Commit and push the branch, open a PR. `main` stays usable the whole
   time.

### Phase 2 — wire up this machine and ZSW-CachyOSRebuild

1. Write `~/.config/chezmoi/chezmoi.toml`:
   ```toml
   sourceDir = "/home/maxii/projects/ZSW-Dotfiles"

   [edit]
       command = "nvim"
   ```
2. In ZSW-CachyOSRebuild (separate PR): add `chezmoi` to
   `packages/pacman.txt` / install step; update the dotfiles step to run
   `chezmoi apply` (or the `apply.sh` shim) after the package step; update
   README/AGENTS ownership table. `capture.sh`/`manifest/home-paths.txt`
   need no change while ownership boundaries stay.
3. Cutover on this machine only after a reviewed `chezmoi diff`: back up
   every mapped path to a tarball, `chezmoi apply`, run the theme step if
   available, verify quickshell bar, kitty, fish, nvim, spicetify.
4. New workflow: edit live, `chezmoi re-add`, commit/push with
   `chezmoi push` (or git). `backup.sh` is gone.

### Phase 3 — optional later: fold `ZSW-CachyOSRebuild/home/` into chezmoi

Would move the 419 non-Dotfiles config files into the same `home/` tree
(`home/dot_config/...`, etc.), delete `capture_home` from `capture.sh`, and
reduce ZSW-CachyOSRebuild to packages, `/etc`, `bootstrap.sh`, `apps/` and
`patches/`. Not part of this migration. Evaluate first: KDE/dconf runtime
state and the 5 theme-generated files are poor chezmoi targets and may need
to stay captured or be generated.

## Validation checklist before declaring done

- [ ] No build artifacts tracked; `git rev-list --all --objects` has no
      `common/obs-twitch-dock/{build,rust/target}` blobs (history rewrite
      only if chosen).
- [ ] `chezmoi --destination <scratch> apply` exits 0 and matches legacy
      `apply.sh` output apart from the documented exclusions.
- [ ] Every row in the mapping table resolves; excluded paths are absent
      from `home/` and listed in `.chezmoiignore`.
- [ ] Templates render: `chezmoi execute-template < home/.../<file>.tmpl`
      yields no `/home/maxii` literal and no `{{`.
- [ ] Modes preserved for private files; symlinks and executables restored.
- [ ] Secret scan clean (`git grep -InE
      '(gho_|ghp_|BEGIN .*PRIVATE KEY|api[_-]?key|token)'` on the new
      tree; review any hits manually).
- [ ] `bash -n` on `apply.sh` and any `run_onchange_*` scripts.
- [ ] On real cutover: `chezmoi status` clean after apply (expected
      exceptions: hybrid spicetify files until `re-add`); desktop starts
      with theme applied.
- [ ] Fresh-`$HOME` restore works end-to-end after the theme system is
      captured.

## Rollback

- Before Phase 2 cutover nothing in `$HOME` changes; abandon the branch or
  restore `main`.
- After cutover: restore the pre-apply tarball for mapped paths, revert the
  `sourceDir` config, checkout `main` and run the old `apply.sh` from the
  previous commit. The two `ZSW-CachyOSRebuild` edits are independent and
  revert cleanly.
- Do not run `git filter-repo` until the migration is proven; keep the
  force-push step separate.
