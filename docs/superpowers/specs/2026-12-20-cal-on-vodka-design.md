# Cal on VODKA: design

- **Status:** Approved 2026-12-20, with the replacement shaders kept. The
  Coast launcher look (3a) was picked on 2026-12-20 from three mockups, with the
  move from VODKA (3b) shown alongside.
- **Date:** 2026-12-20

## Intent

Cal's PS5 approach is blocked: the project cannot research the game files, so
nothing can be run. Cal becomes a Windows compatibility layer for the Xbox
Series build instead, based on VODKA, which already runs the game.

The new code takes over the existing `JamesCicada/Cal` repository, so its 105
stars, 14 forks, issues and URL stay. (Decided by the maintainer.)

## Goals

1. A Cal build that plays at least as well as VODKA v0.8.1 on the same PC.
2. Selected larp-more-better fixes, each shown to help before it is kept.
3. A mod manager inspired by PengVIn, for Windows.
4. Cal's own name, launcher identity, updates and support links.

## Non-goals

- PS5 support. That work is archived, not continued.
- A native Linux or Vulkan port. VODKA's experimental Proton support stays as
  it is, untested by us.
- Merging all three codebases. VODKA is the base; the others are sources.

## What would make this a failure

- A Cal update that installs VODKA over Cal.
- Cal changing or losing a VODKA user's saves, settings or cache.
- Missing credit for the people whose code this is.

## Constraints

- **Licence.** VODKA, larp-more-better and PengVIn are GPL-3.0-or-later. Cal and
  AnyPS5 are GPL-2.0-only. The new `main` is GPL-3.0-or-later and contains no
  code from old Cal or AnyPS5. The bot, site and scripts have several authors,
  so they are rewritten, not copied, unless every author agrees to relicense.
- **Game content.** No game files, keys or links to them. Users supply their own
  copy. This carries over from Cal's current rules, with one exception: VODKA's
  replacement shaders are kept (section 4).
- **Hardware.** We can test on one PC: RTX 4060 8 GB, Windows 11. AMD and other
  NVIDIA cards are untested by us, and the docs say so.

## Approaches considered

| Approach | Trade-off |
| --- | --- |
| **VODKA as base (chosen)** | Full history, tests, installer and launcher; needs rebranding |
| larp-more-better as base | Newer shader compiler work, but only 5 commits of history to work from |
| PengVIn as base | Best mod system, but Linux-only with no Windows code |

| Where it lives | Trade-off |
| --- | --- |
| **Existing Cal repo (chosen)** | Keeps stars and URL; old work moves to a branch |
| New repo | Cleanest split, but starts at zero stars |

## Design

### 1. Repository switch

Everything is built and tested locally first. The public switch comes last:

1. Rename `main` to `ps5-archive` on GitHub and tag it. No force-push is needed
   and no history is lost.
2. Push the new code as `main` and make it the default branch.
3. Update the description, licence, README and progress page.
4. Close PR #37 and issue #39 with a note explaining the change.

The README opens with a short notice that Cal changed direction, so people who
starred the PS5 project know what they are looking at.

Each public step needs the maintainer's go-ahead when it happens.

### 2. Baseline

Build unmodified VODKA v0.8.1 and run its own checks. Then play a fixed test
route with the maintainer's copy of the game and record FPS, 1% lows, video
memory and any visual faults. Every later change is compared with this.

The maintainer has already played VODKA on this PC: it works well, but not
perfectly. The faults they saw go into the baseline and set the order of stage D.

### 3. Identity

- **Updater first.** VODKA's launcher updates from `skuza-oss/vodka` and a
  mirror. Updates are disabled until Cal has its own releases, then point only
  at `JamesCicada/Cal`.
- **Separate data.** VODKA uses `%LOCALAPPDATA%\larp`. Cal gets its own folder,
  app identifier, install location and registry keys.
- **Names and links.** Replace the name, icons, donation, chat and bug-report
  links. Internal `larp-*` crate names and the `vodka.exe` file names stay, so
  mods keep working and upstream fixes still apply.
- **Credits.** Every upstream credit and licence notice stays. VODKA, skuza,
  larp-more-better and PengVIn are credited in the README and launcher.

### 3a. Launcher look

This is the first piece of Cal built after the baseline. Cal gets its own look,
not VODKA's with a new name:

- A new Home page, opened by default: Play, the current graphics setup, whether
  the game, shaders and mods are ready, and the move from VODKA until it is done
  or dismissed. VODKA opens on Settings and has no such page.
- Home, Settings, Mods, Saves and System as the main sections.
- Its own layout, colours, icon and startup screen. The maintainer chose
  Coast over Workbench and Paper: a dark green side menu, a sunrise scene with a
  large Play button, then cards.
- The settings themselves, keyboard use, translations and right-to-left layout
  keep working. Styling goes in Cal's own files so VODKA's changes still merge.

### 3b. Move from VODKA

Cal finds an existing VODKA setup and offers one screen with a checkbox and size
for each item. Everything is copied and VODKA's files are never changed.

| Item | Default | Rule |
| --- | --- | --- |
| Saves | On | Uses the existing import, which backs up Cal's saves first |
| Settings and key bindings | On | VODKA's own folder paths are not carried over |
| Mods and their settings | On | Includes which are on; a mod already in Cal is not overwritten |
| Compiled shaders and pipelines | On | Entries Cal cannot use are rebuilt |
| Game data caches | Off | Can be several GB; Cal rebuilds them otherwise |
| Downloaded runtimes | On | Only files matching the launcher's known checksums |

- It refuses to start while VODKA or Cal's game is running, or without enough
  free space. It can be cancelled, and running it again finishes the rest.
- The startup manifest is tied to the exact program file, so Cal rebuilds it
  once. Shader and pipeline files check themselves before use.
- Shader reuse lasts while Cal and that VODKA version share the same shader
  translator. The screen says some shaders may still need preparing, and never
  promises none. Reuse is measured before release.

### 4. Replacement shaders

VODKA's 110 replacement shaders are kept, with its full git history, so future
VODKA releases can be merged normally. (Decided by the maintainer.)

At least 64 of them say in their header that they began as a translation of the
game's own shader. Publishing them is an accepted takedown risk to the
repository. The new contribution rules name them as the only exception to the
ban on game-derived material; new ones are not accepted.

### 5. larp-more-better fixes

One change at a time, each with a test and a baseline comparison, in this order:

1. Native ray-tile sorting (`CS_SortRayTiles` and its sibling sort).
2. Shared-memory bounds and merge-barrier fixes.
3. Video-memory spill guard for 8 GB cards.
4. Other shader compiler passes, only where they measurably help.

VODKA already has its own version of some of these. Where it does, keep the one
that tests better. `larp-recomp` is not ported: it reimplements specific game
functions.

### 6. Mod manager

VODKA already loads `.dll` and `.asi` mods and can switch them on and off. Add,
in this order: mod details (name, version, author, description), per-mod
settings, then a browsable catalogue with checksum-verified downloads. Existing
mods must keep working. This gets its own design before work starts.

## Order of work

| Stage | Done when |
| --- | --- |
| A. Baseline | Unmodified VODKA builds, passes its checks and plays the test route |
| B. Identity, look and move | Cal has its own look, copies a VODKA setup, runs beside VODKA without touching its data and cannot update to it |
| C. Public switch | New `main` is live, the PS5 work is on `ps5-archive`, stars intact |
| D. More fixes | Each kept change beats or matches the baseline |
| E. Mod manager | Separate design approved and built |

A to C are the first plan. D and E are planned separately.

## Left to the builder

Data folder name, test route and icon design.
