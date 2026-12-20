# Cal on VODKA Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Turn VODKA v0.8.1 into Cal, safe to run beside VODKA, give it the Coast launcher and a full move from VODKA, and make it the new `main` of `JamesCicada/Cal`.

**Architecture:** A `cal-next` branch starts at VODKA's v0.8.1 commit with its full history, so later VODKA releases can be merged. Identity changes are kept to a few files and one translation hook instead of a mass rename. GitHub changes only in the last task.

**Tech Stack:** Rust 1.98.1, Tauri 2, TypeScript, PowerShell, NSIS, Direct3D 12.

**Spec:** `docs/superpowers/specs/2026-12-20-cal-on-vodka-design.md`

## Global Constraints

- Work in `D:\Code\Cal-next` on branch `cal-next`. Never change `D:\Code\Cal`'s `main`.
- The new code is GPL-3.0-or-later and contains nothing copied from old Cal or AnyPS5.
- No game files, keys or links to them. VODKA's replacement shaders stay unchanged.
- Never write to the maintainer's VODKA install or data: `%LOCALAPPDATA%\VODKA`, `%APPDATA%\app.skuza.vodka`, `%LOCALAPPDATA%\app.skuza.vodka`, `%LOCALAPPDATA%\larp`.
- Keep every upstream copyright, licence and credit line.
- Keep `larp-*` crate names, `LARP_*` variables, `vodka.exe`, `vodka-launcher.exe` and the `VODKA-BUILD-ID` stamp. Mods, driver profiles and upstream merges depend on them.
- App identifier: `io.github.jamescicada.cal`. Install folder: `%LOCALAPPDATA%\Cal`. Command-line fallback data: `%LOCALAPPDATA%\CalData`.
- Coast's layout rules live in `launcher/src/coast.css`, imported last. Change VODKA's own CSS files only for theme tokens, so upstream changes still merge.
- Colours come from the 14 theme tokens, so every theme works. No game artwork, logos, fonts or place names.
- Every new visible string goes through `t()`/`tx()` and is added to every catalog in `launcher/src/locales`.
- Build order: launcher look first (Tasks 2 to 4), shown to the maintainer, then the rest.
- Nothing is pushed, closed or changed on GitHub before Task 13, and each step there needs a go-ahead.

## Review Focus

1. A game folder that already holds VODKA's `data` or `bindings.ini`: Cal must not adopt and change them (Task 6).
2. GitHub unreachable while Cal checks for updates: it must never fall back to VODKA's mirror (Task 5).
3. Importing saves while VODKA is installed: VODKA's files must be byte-for-byte unchanged (Task 7).
4. A user of a non-English launcher: the name must be Cal there too (Task 10).
5. Moving from VODKA with a full disk, or cancelling halfway: both programs still work and a second run finishes (Task 7).
6. A German or Arabic launcher at the smallest window size, 820×560: the side menu and Play stay whole and reachable (Tasks 2 and 3).
7. Uninstalling Cal while VODKA is installed: VODKA's files, shortcuts and registry keys must remain (Task 9).

---

### Task 1: Baseline

**Files:**
- Create: `docs/baseline/v0.8.1.md`

**Produces:** the `cal-next` worktree, and the baseline every later task is compared with.

- [ ] **Step 1: Create the worktree**

```powershell
git -C D:\Code\Cal remote add vodka https://github.com/skuza-oss/vodka.git
git -C D:\Code\Cal fetch --no-tags vodka refs/tags/v0.8.1:refs/tags/vodka-v0.8.1
git -C D:\Code\Cal worktree add -b cal-next D:\Code\Cal-next vodka-v0.8.1
git -C D:\Code\Cal-next rev-parse --short HEAD
```

Expected: `da4549a`.

- [ ] **Step 2: Move the approved spec and this plan** into the same paths in `D:\Code\Cal-next` and commit them: `docs: add Cal design and plan`.
- [ ] **Step 3: Run the checks**

```powershell
$env:DXC = 'C:\Program Files (x86)\Windows Kits\10\bin\10.0.26100.0\x64\dxc.exe'
.\scripts\check.ps1
```

Expected: `Full checks passed.` Record any failure in the baseline. It is an upstream or local-tool failure, so find out which before going on.

- [ ] **Step 4: Build the package**

Run: `.\scripts\build-release.ps1 -SkipInstaller`
Expected: `dist\vodka-win64.zip` and `dist\SHA256SUMS.txt`.

- [ ] **Step 5: Play the test route.** The maintainer plays their installed VODKA v0.8.1, since this build would share its data. Same save, graphics settings and resolution each time: load, drive five minutes through the city, enter and leave an interior, then night driving in rain. Record average FPS, 1% lows, peak VRAM and every fault, with the time and a screenshot of each.
- [ ] **Step 6: Write `docs/baseline/v0.8.1.md`** with the PC, driver, settings, mods in use, check results, measurements and fault list. Commit: `docs: record the VODKA v0.8.1 baseline`.

### Task 2: Coast theme, side menu and startup screen

**Files:**
- Create: `launcher/src/coast.css`, `launcher/src/cal-mark.ts`, `launcher/public/brand/cal.svg`
- Modify: `launcher/src/palette.ts`, `launcher/src/types.ts:25`, `launcher/src/theme.css`, `launcher/src/shell.ts`, `launcher/index.html`, `launcher/public/boot-splash.css`, `launcher/src/brand-dawn.css`, `launcher/src-tauri/src/config.rs`, `launcher/src-tauri/src/window_state.rs`, `launcher/src-tauri/src/main.rs` (link allowlist), `launcher/src-tauri/tauri.conf.json` (`backgroundColor`)
- Test: `launcher/tests/theme-contrast.test.mjs`, `launcher/tests/navigation.test.mjs`, the Rust `tests` modules

**Produces:** theme preset `coast`; `export const calMark: string` (inline SVG that takes its colours from the tokens); `.app-frame` laid out as a side menu and a content column.

- [ ] **Step 1: Write the failing tests.** The preset list becomes seven, starting `['coast', 'Coast']`, and `ember` is named `Ember`. `Theme::default().preset` is `coast`, validation accepts it, and `preset_caption("coast")` is `0x0029_2814`. An unknown preset falls back to `coast`. Existing contrast tests cover `coast` too.
- [ ] **Step 2: Run** `pnpm test` in `launcher` and `cargo test --locked theme` in `launcher/src-tauri`. Expected: the changed tests fail.
- [ ] **Step 3: Add the theme** as the default everywhere `ember` is the default. Saved themes keep working.

| Token | Value | Token | Value |
| --- | --- | --- | --- |
| `bg` | `#0e1c1d` | `fg-muted` | `#a9bbb6` |
| `bg-elevated` | `#142829` | `fg-subtle` | `#849b96` |
| `surface` | `#1b3436` | `accent` | `#f0c75e` |
| `surface-hover` | `#24474a` | `accent-fg` | `#1d1705` |
| `border` | `#213a3c` | `ok` | `#7ed9a0` |
| `border-strong` | `#3d5f61` | `warn` | `#ffb072` |
| `fg` | `#f2ecdc` | `danger` | `#ff8f82` |

If a token fails the contrast test, adjust that token only and report it.

- [ ] **Step 4: Replace the top header with the side menu.** It sits on the inline start side, full height, 176 px wide (152 px below 860 px), slightly darker than the page. Top to bottom: the Cal mark and the word `Cal`, the main sections, then a Discord link at the bottom. The selected section is a plain filled row, not a slanted slab. Set `aria-orientation="vertical"` and make Up and Down move between sections; existing shortcuts keep working. Window controls stay top right, the empty top strip still drags the window, and page content never sits under them.
- [ ] **Step 5: Remove what is VODKA's own brand from the shell:** the wordmark, its mark, the slants, the Fluxer and Ko-fi buttons. The Discord link opens `https://discord.gg/RTwXeccCqD` through the Rust link allowlist.
- [ ] **Step 6: Draw the mark and startup screen.** The mark is a rounded square holding a low sun over two waves, readable at 16 px. The startup screen shows it with the word `Cal`: the sun rises once, in no more time than the current animation. Reduced motion shows it still. No VODKA shapes remain in the splash, and the page never flashes another colour before it.
- [ ] **Step 7: Look at it** in a browser through the existing test or dev fixtures at 1040×700 and 820×560, in Coast and Paper, in English, German and Arabic. Save screenshots next to the task report.
- [ ] **Step 8: Run** `.\scripts\check.ps1 -Scope Launcher`. Expected: `Launcher checks passed.` Commit `launcher: add the Coast look and side menu`.

### Task 3: Home page

**Files:**
- Create: `launcher/src/pages/home.ts`
- Modify: `launcher/src/pages/play.ts`, `launcher/src/shell.ts`, `launcher/src/state.ts`, `launcher/src/actionbar.ts`, `launcher/src/paths.ts`, `launcher/src/main.ts`, `launcher/src/coast.css`, `launcher/src/locales/*`
- Test: `launcher/tests/home.test.mjs`, `launcher/tests/navigation.test.mjs`, `launcher/tests/play.test.mjs`

**Consumes:** Task 2's side menu and tokens; `playHeading()`, `graphicsSummary()`, `updateActionbar()`.
**Produces:** `export const homePage: Page`; an empty `<div id="home-extra"></div>` as the first card slot, filled by Task 8. The internal tab id stays `Play`; its label is `Home`.

- [ ] **Step 1: Write the failing tests.** Sections are `Home, Settings, Mods, Saves, System` in that order. Cal opens on Home. Choosing Home after setup stays there instead of going to Settings. First-run setup still takes its place until setup is done. Home's main button is disabled, says Stop, or says Play in exactly the cases the bottom bar's button does. A problem with the game folder shows on Home with a button that opens the right setting.
- [ ] **Step 2: Run** `pnpm test`. Expected: the new tests fail.
- [ ] **Step 3: Build the page.** Top: a full-width scene of a low sun over layered hills and water, an inline SVG coloured from the tokens, with `playHeading()` as the title, `graphicsSummary()` under it, and the Play button with its options menu. Below: cards in two columns. `This PC` shows graphics card and memory, whether shaders are ready, and how many mods are on, each linking to its page. While the game runs or shaders prepare, the top shows that state and progress.
- [ ] **Step 4: Avoid two Play buttons.** On Home the bottom bar hides its launch buttons but keeps status, progress and the version menu. Both places share one state function and one options menu.
- [ ] **Step 5: Remove the old redirects** from `Play` to `Settings` in `shell.ts` and `paths.ts`, and keep every other path into Settings working.
- [ ] **Step 6: Look at it** as in Task 2 step 7, plus: game folder missing, first run, shaders preparing, game running, crash notice.
- [ ] **Step 7: Run** `.\scripts\check.ps1 -Scope Launcher`. Expected: `Launcher checks passed.` Commit `launcher: add the Home page`.

### Task 4: Coast in the game's F10 menu

**Files:**
- Modify: `crates/larp-overlay/src/theme.rs`, `crates/larp-overlay/src/perf/graph.rs:172`

**Produces:** `Theme::COAST`, parsed from `coast`, with Task 2's values. An empty or unknown value keeps today's fallback.

- [ ] **Step 1: Add `coast`** to the preset lists in both files' tests and assert that it parses to accent `#f0c75e`. Run `cargo test --locked -p larp-overlay`. Expected: it fails.
- [ ] **Step 2: Add the theme** and run the same command. Expected: it passes. Commit `overlay: add the Coast theme`.

### Task 5: Updates can only come from Cal

**Files:**
- Modify: `launcher/src-tauri/src/updater.rs`, `launcher/src-tauri/src/updater/history.rs`, `launcher/src-tauri/src/platform/mod.rs:25-33,55-65`
- Delete: `scripts/publish-mirror.ps1`, its cases in `scripts/tests/build-release.ps1` and its path in `.github/workflows/linux.yml`
- Test: the `tests` modules in the same Rust files

**Produces:** `REPO = "JamesCicada/Cal"`; `ASSET_NAME = "cal-win64.zip"`; `Source` with only `GitHub`; `platform::UPDATES = false`.

- [ ] **Step 1: Write the failing tests**

```rust
#[test]
fn updates_never_come_from_vodka() {
    assert_eq!(Source::GitHub.api(), "https://api.github.com/repos/JamesCicada/Cal/releases");
    assert_eq!(Source::GitHub.page(), "https://github.com/JamesCicada/Cal/releases");
    assert_eq!(ASSET_NAME, "cal-win64.zip");
    assert!(!allowed_update_url("https://git.gtahub.st/skuza/vodka/releases/download/v9.0.0/vodka-win64.zip"));
    assert!(!allowed_update_url("https://github.com/skuza-oss/vodka/releases/download/v9.0.0/vodka-win64.zip"));
    assert!(allowed_update_url("https://github.com/JamesCicada/Cal/releases/download/v9.0.0/cal-win64.zip"));
}

// platform/mod.rs
#[test]
fn updates_are_off_until_cal_has_releases() {
    assert!(authorize_update().is_err());
}
```

- [ ] **Step 2: Run them.** In `launcher/src-tauri`: `cargo test --locked updates_`. Expected: both fail.
- [ ] **Step 3: Implement.** Remove `Source::Mirror`, `mirror_attachment` and both fallback paths. `allowed_update_url` accepts `github.com` only under `/JamesCicada/Cal/`; redirects may still go to GitHub's own asset hosts. Set `UPDATES` to `false`, with the error `Automatic updates are off in this version of Cal.` Use `update_mode: "manual"` and `archive: "cal-win64.zip"`, which makes the launcher show its existing **Open releases** menu. Change `user_agent` to `Cal-Launcher/{CURRENT_VERSION}`. Update the old mirror tests to expect a plain GitHub failure.
- [ ] **Step 4: Run** `.\scripts\check.ps1 -Scope Launcher`. Expected: `Launcher checks passed.`
- [ ] **Step 5: Confirm no update path is left.** `git grep -nE 'gtahub|lucia\.st|skuza-oss/vodka/releases' -- launcher/src-tauri/src/updater* launcher/src-tauri/src/platform` shows only the rejected URLs in tests.
- [ ] **Step 6: Commit** `launcher: take updates only from Cal`.

### Task 6: Separate data folders

**Files:**
- Modify: `launcher/src-tauri/tauri.conf.json` (`identifier`), `crates/larp-core/src/config.rs:74`, `crates/larp-hle/src/modules/gameinput/mnk.rs:1373,1391,1441`, `launcher/src-tauri/src/platform/windows/paths.rs`, `launcher/src-tauri/src/main.rs` (legacy folder and portable marker)
- Test: the `tests` modules in those files, `launcher/src-tauri/src/tests_contract.rs`

**Produces:** `larp_core::config::APP_DIR: &str = "CalData"`, used by `larp-core` and `larp-hle`; portable marker `cal-portable.txt`.

- [ ] **Step 1: Write the failing tests.** Change the expected folder in the existing `config.rs` and `mnk.rs` tests from `larp` to `CalData`. Add to `paths.rs`, after splitting the folder choice out of `initial` as `fn data_dir(beside: Option<&Path>, base: &Path, env: Option<PathBuf>) -> PathBuf`:

```rust
#[test]
fn a_data_folder_in_the_game_folder_is_not_adopted() {
    let temp = tempfile::tempdir().unwrap();
    let game = temp.path().join("game");
    std::fs::create_dir_all(game.join("data")).unwrap();
    let base = temp.path().join("base");
    assert_eq!(data_dir(None, &base, None), base.join("data"));
    assert_eq!(data_dir(Some(&game), &base, None), game.join("data"));
    let set = temp.path().join("set");
    assert_eq!(data_dir(Some(&game), &base, Some(set.clone())), set);
}
```

- [ ] **Step 2: Run** `cargo test --locked -p larp-core --lib config` and `cargo test --locked -p larp-hle --lib mnk`, then `cargo test --locked data_folder` in `launcher/src-tauri`. Expected: the changed and new tests fail.
- [ ] **Step 3: Implement.** Use the identifier and folder names from Global Constraints. `initial` no longer takes `data` or `bindings.ini` from the game folder. Drop the `F:/UserData/larp-launcher` fallback and `use_legacy_directory`. Accept `cal-portable.txt`, not `vodka-portable.txt`. Explicit `LARP_*` variables keep working.
- [ ] **Step 4: Find other shared places.** Run `git grep -nE 'join\("larp"\)|app\.skuza\.vodka|vodka-portable'`. Only save import and Linux code may remain.
- [ ] **Step 5: Run** `.\scripts\check.ps1`. Expected: `Full checks passed.`
- [ ] **Step 6: Commit** `cal: keep data apart from VODKA`.

### Task 7: Copy a VODKA setup

**Files:**
- Create: `launcher/src-tauri/src/vodka_move.rs`, `launcher/src-tauri/src/vodka_move/copy.rs`, `launcher/src-tauri/src/vodka_move/tests.rs`
- Modify: `launcher/src-tauri/src/main.rs` (commands), `launcher/src-tauri/src/platform/windows/paths.rs` (`save_candidates`)

**Consumes:** the existing save import, which backs up the destination; the launcher's config lock; runtime checksum checks.
**Produces:**

```rust
pub enum Item { Saves, Settings, Mods, Shaders, GameData, Runtimes } // camelCase in JSON
pub struct Found { base: PathBuf, items: Vec<FoundItem> }
pub struct FoundItem { item: Item, bytes: u64, default_on: bool }
pub struct Outcome { item: Item, copied: u64, skipped: u64, error: Option<String> }
pub struct Progress { item: Item, done: u64, total: u64 }
// commands: find_vodka() -> Option<Found>; move_from_vodka(items: Vec<Item>) -> Vec<Outcome>; cancel_vodka_move()
// event: "vodka-move-progress" with Progress
```

| Item | From | Rule |
| --- | --- | --- |
| Saves | `data/7952987A`, `data/achievements` | Existing import for saves; achievements only where Cal has none |
| Settings | `launcher-config.json`, its `bindings.ini` | Keep Cal's own folders. Take the game folder only if Cal has none |
| Mods | the mods folder, with on/off state and `.ini` files | Never overwrite |
| Shaders | `cache/shaders`, `cache/pipelines` | Merge, skipping names that exist |
| GameData | `cache/dstorage`, `cache/images` | Each folder only if Cal's is empty: its index must match its data |
| Runtimes | beside VODKA's `vodka.exe` | Only files that pass the launcher's checksum |

Read `dataDir`, `cacheDir` and `modsDir` from VODKA's own config, since players change them.

- [ ] **Step 1: Write the failing tests** on fixture folders: every source file's path, hash and modified time is the same after a move; a custom `cacheDir` is found; Cal's paths survive the settings copy; an existing Cal mod survives; a cancelled copy leaves no partial file under a final name, and a second run completes it; too little free space is refused before anything is copied, naming the amount needed; a running `vodka.exe` is refused; a symlink or junction inside the source is not followed; a runtime with a wrong checksum is skipped; one failing item does not stop the others.
- [ ] **Step 2: Run** `cargo test --locked vodka_move` in `launcher/src-tauri`. Expected: they fail.
- [ ] **Step 3: Implement.** Open sources read-only. Copy to a temporary name in the destination folder, then rename. Never delete or rename anything in the source. Run off the UI thread.
- [ ] **Step 4: Offer VODKA in the Saves page too.** Split the search into `save_candidates_in(local, roaming)` and put `app.skuza.vodka/data`, labelled `VODKA`, first.
- [ ] **Step 5: Run** `.\scripts\check.ps1 -Scope Launcher`, then commit `launcher: copy a VODKA setup`.

### Task 8: Move from VODKA screen

**Files:**
- Create: `launcher/src/pages/move.ts`, `launcher/tests/move.test.mjs`
- Modify: `launcher/src/pages/home.ts`, `launcher/src/pages/first-run.ts`, `launcher/src/pages/settings/sections.ts`, `launcher/src/coast.css`, `launcher/src/locales/*`

**Consumes:** Task 7's commands and event, Task 3's `#home-extra`.

- [ ] **Step 1: Write the failing tests.** The Home card appears only when `find_vodka` returns something and the move is neither done nor dismissed. The list shows each item's size and starts with `default_on`. Nothing ticked disables the copy button. The result names what failed and offers to try again.
- [ ] **Step 2: Build it.** A Home card, `Move from VODKA`, opens the checklist; first-run setup offers it too. It shows progress and Cancel while copying, then the result. After that it stays reachable from Settings → Launcher. Say: `VODKA keeps working. Cal only copies.` and `Some shaders may still need preparing.`
- [ ] **Step 3: Try it on copies** of real VODKA folders in a temporary folder, never the originals. Then measure reuse: `vodka.exe prepare-shaders` with Cal's build against the copied cache, recording cached and translated counts.
- [ ] **Step 4: Run** `.\scripts\check.ps1 -Scope Launcher`, then commit `launcher: add the move from VODKA screen`.

### Task 9: Cal installer and package

**Files:**
- Rename: `scripts/vodka-setup.nsi` to `scripts/cal-setup.nsi`
- Modify: `scripts/build-release.ps1:283-286`, `scripts/tests/build-release.ps1`, `scripts/release-check.ps1`, `launcher/src-tauri/tauri.conf.json` (`productName`, `title`), `launcher/src-tauri/icons/icon.ico`, `launcher/src-tauri/icons/icon.png`

**Produces:** `dist\cal-win64.zip`, `dist\Cal-Setup.exe`, `dist\SHA256SUMS.txt`.

- [ ] **Step 1: Change the packaging test first.** Expect `cal-win64`, `cal-win64.zip` and `Cal-Setup.exe`. Add a check that the installer script contains `!define APP_NAME "Cal"` and `!define PUBLISHER "JamesCicada"`, and that `VODKA` does not occur outside comments.
- [ ] **Step 2: Run** `.\scripts\tests\build-release.ps1`. Expected: it fails on the first new name.
- [ ] **Step 3: Implement.** The installer derives its folder, shortcuts and registry keys from `APP_NAME`, so set the two defines and the visible text. Export the icon from `launcher/public/brand/cal.svg`, 16 to 256 px.
- [ ] **Step 4: Run** `.\scripts\tests\build-release.ps1`. Expected: exit code 0.
- [ ] **Step 5: Install NSIS 3** after asking the maintainer, then run `.\scripts\build-release.ps1`. Expected: all three files above.
- [ ] **Step 6: Test install and uninstall.** List VODKA's install files with hashes, its shortcuts and `HKCU\Software\VODKA` before. Install and uninstall Cal. The list must be identical after.
- [ ] **Step 7: Commit** `release: package Cal under its own name`.

### Task 10: Name, links and credits in the launcher

**Files:**
- Modify: `launcher/src/i18n.ts`, `launcher/src/updates.ts`, `launcher/src/backend-text.ts`, `launcher/src/pages/settings/selector.ts:217`, `launcher/index.html`, `launcher/src-tauri/src/main.rs:728-736`, `launcher/src-tauri/src/diagnostics.rs:18`, `launcher/src-tauri/src/diagnostics/tests.rs:205`, `launcher/src-tauri/src/shortcut.rs`
- Test: `launcher/tests/localization.test.mjs`, `launcher/tests/navigation.test.mjs`

**Produces:** `export function brand(text: string): string` in `i18n.ts`, replacing the whole word `VODKA` with `Cal`.

- [ ] **Step 1: Write the failing tests.** For every language in `LAUNCHER_LANGUAGES`, load it and assert that `t('Set up VODKA')` contains `Cal` and not `VODKA`. Assert that arguments are left alone: `t('Installed v{0}', 'VODKA')` still contains `VODKA`. Assert that `vodka.exe` is unchanged by `brand`.
- [ ] **Step 2: Run** `pnpm test` in `launcher`. Expected: the new tests fail.
- [ ] **Step 3: Implement.** `t()` looks up the original key, applies `brand` to the template, then inserts arguments. Locale files stay untouched, so upstream translations still merge. Apply `brand` to backend messages in `backend-text.ts`, and change literals that bypass `t()` by hand.
- [ ] **Step 4: Change the links.** `releases` goes to `https://github.com/JamesCicada/Cal/releases`; `ISSUE_URL` uses `https://github.com/JamesCicada/Cal/issues/new`. Task 2 already replaced the community links. Keep the hash-pinned `vodka-runtimes` download.
- [ ] **Step 5: Add a credits line** in Settings → Launcher: `Cal is based on VODKA by skuza, a fork of larp.` This string bypasses `brand`. Link VODKA, larp-more-better and PengVIn through the allowlist. Extend the credit when their code is ported.
- [ ] **Step 6: Update upstream tests** that expect the old displayed name, then run `.\scripts\check.ps1 -Scope Launcher`. Expected: `Launcher checks passed.`
- [ ] **Step 7: Look at every page** of the launcher in English, German and Arabic. `VODKA` appears only in the credits and as a save source.
- [ ] **Step 8: Commit** `launcher: show Cal's name, links and credits`.

### Task 11: Project documents and GitHub files

**Files:**
- Modify: `README.md`, `CONTRIBUTING.md`, `AGENTS.md`, `CLAUDE.md`, `CHANGELOG.md`, `.github/ISSUE_TEMPLATE/*`, `.github/scripts/pr-queue.mjs:334`, `.github/workflows/anti-malware-comments.yml:54`, `docs/development/agents.md`
- Delete: `.github/FUNDING.yml`, `.github/workflows/pr-queue.yml`
- Create: `docs/development/upstream.md`, `site/index.html`, `.github/workflows/pages.yml`

- [ ] **Step 1: Write the README opening** exactly:

```markdown
# Cal

Cal runs the Xbox Series version of the game on Windows, using a copy you supply.

> **Cal changed direction in December 2026.** It began as a PS5 project. That
> work is kept on the [`ps5-archive`](https://github.com/JamesCicada/Cal/tree/ps5-archive) branch.

Cal is based on [VODKA](https://github.com/skuza-oss/vodka) by skuza, a fork of
`larp`, and is licensed under GPL-3.0-or-later.
```

Keep VODKA's requirements and setup sections with Cal's names, and link Cal's Discord. State that Cal is tested only on an RTX 4060 8 GB with Windows 11, and that there are no downloads yet.

- [ ] **Step 2: Add the content rule** to `CONTRIBUTING.md`: no game files, leaked source, keys, extracted assets or other game-derived material; VODKA's existing `shaders/replace` files are the only exception, and new translated shaders are not accepted.
- [ ] **Step 3: Write `docs/development/upstream.md`:** fetch the new VODKA tag, merge it on a branch, resolve identity files in Cal's favour, rerun Task 5 step 5 and Task 6 step 4, run all checks, replay the test route.
- [ ] **Step 4: Write the new page and workflow from scratch.** One static page with the README's opening and a link to the repository, deployed by GitHub's Pages actions on pushes to `main` that touch `site/**`. Do not open the old site's source while writing it.
- [ ] **Step 5: Check** that `git grep -nE 'skuza|fluxer|ko-fi|gtahub' -- README.md CONTRIBUTING.md .github docs` shows only credits, source references and the upstream guide. Run `node --test scripts/tests/*.mjs` and `.\scripts\tests\release-check.ps1`; both must pass.
- [ ] **Step 6: Commit** `docs: introduce Cal`.

### Task 12: Prove it beside VODKA

**Files:**
- Create: `docs/baseline/cal-first-build.md`

- [ ] **Step 1: Run** `.\scripts\check.ps1`, then `.\scripts\build-release.ps1` from a clean checkout. Both must succeed.
- [ ] **Step 2: Snapshot VODKA.** With VODKA closed, record path, size and SHA-256 for every file in the four protected folders.
- [ ] **Step 3: Install Cal, move the VODKA setup over and play the Task 1 route** with the same settings and mods. The maintainer plays and records the same measurements.
- [ ] **Step 4: Compare the snapshot.** Expected: no differences.
- [ ] **Step 5: Compare play.** Pass: average FPS and 1% lows within 3% of the baseline over three runs, no higher peak VRAM beyond run-to-run variation, and no new faults. No rendering code changed, so investigate any miss instead of accepting it.
- [ ] **Step 6: Open VODKA.** It starts, sees its own saves and still reports its own version.
- [ ] **Step 7: Commit** `docs: record the first Cal build`.

Known limit: both programs use the NVIDIA driver profile named `larp`, because both run `vodka.exe`. They write the same recommended values.

### Task 13: Public switch

Ask the maintainer before each step that changes GitHub. Record the star count first: 105 on 2026-12-20.

- [ ] **Step 1: Review what will be published.** Search `cal-next` for personal paths, email addresses, keys, game files and files over 20 MB. Show the maintainer the result.
- [ ] **Step 2: Tag and rename the old branch**

```powershell
git -C D:\Code\Cal tag ps5-final origin/main
git -C D:\Code\Cal push origin ps5-final
gh api -X POST repos/JamesCicada/Cal/branches/main/rename -f new_name=ps5-archive
```

- [ ] **Step 3: Push the new `main` and make it the default**

```powershell
git -C D:\Code\Cal push origin cal-next:main
gh repo edit JamesCicada/Cal --default-branch main
```

Expected: a normal push, with no force.

- [ ] **Step 4: Update the repository description** to `Runs the Xbox Series version of the game on Windows. Based on VODKA.` Keep the homepage.
- [ ] **Step 5: Close PR #37 and issue #39** with text the maintainer approves. Thank the author of the pull request and say where the old code lives.
- [ ] **Step 6: Check the result.** Stars are still about 105, GitHub shows GPL-3.0, `ps5-archive` and `ps5-final` open, the Pages site shows the new page, and a fresh clone passes `.\scripts\check.ps1`.

To undo: rename the new `main` to `cal-next`, rename `ps5-archive` back to `main`, and set it as default.
