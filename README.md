# Падик · Padik

**Дурак и техасский холдем на подъездном столе. Иногда — до утра.**  
**Durak and Texas Hold’em on a stairwell table. Sometimes till morning.**

[![Tauri 2](https://img.shields.io/badge/Tauri-2-24C8DB?logo=tauri&logoColor=white)](https://tauri.app)
[![Svelte 5](https://img.shields.io/badge/Svelte-5-FF3E00?logo=svelte&logoColor=white)](https://svelte.dev)
[![Rust](https://img.shields.io/badge/Rust-1.98-000000?logo=rust&logoColor=white)](https://www.rust-lang.org)
![Rust tests](https://img.shields.io/badge/Rust%20tests-34%20passed-2ea44f)
![Platforms](https://img.shields.io/badge/platform-Windows%20%7C%20Android-4b5563)
[![License: MIT](https://img.shields.io/badge/license-MIT-d4a24e.svg)](LICENSE)

[English](#english) · [Русский](#русский)

![Padik icon set](docs/screenshots/v1a/icon-preview.png)

---

## English

**Padik 1.0.1A** is an offline-first card-game app for a group of friends: classic *podkidnoy Durak*, no-limit *Texas Hold’em* and the classic **Spider Solitaire**, with the atmosphere of a yard table. Windows and Android, local-network multiplayer, no accounts, no server and no mandatory internet. English screenshots for this section live in [`docs/screenshots/v1a/en`](docs/screenshots/v1a/en); the Russian section below uses its own Russian set in [`docs/screenshots/v1a/ru`](docs/screenshots/v1a/ru).

### What’s new in 1.0.1A

- **Spider Solitaire.** A classic single-player patience on 104 cards: 10 columns, 6 cards in the first four and 5 in the rest, 50 cards in stock. Pick a same-suit descending run, click a valid column to place it on the next higher rank, deal one card per column, undo, switch between 1 / 2 / 4 suits, collect K→A runs in the foundations and win after eight of them. It uses the **same Padik photo tables and the same dark/amber interface** as Durak and Poker, with hints, a help card and a win screen; no network or bots involved.
- **Crude yard banter, rewritten.** Bots now speak like proper yard toughs: 1990s street slang, prison jargon, card-table banter, nerve and mild profanity (ru: «бля», «нахер», «пиздец»; English keeps the tone with “damn”, “screwed” and the like). Lines are short, situational and varied — not flat greetings. About 60 new phrases cover attacks, defence, passing on, taking, passing, trumps, low cards, exits, losing and pagon. Profanity can be switched off entirely with the **Bot banter** toggle.
- **Mobile corner buttons fixed.** On phones with a top safe-area inset the opponents strip could slide under the settings/exit buttons and eat their taps. The game top bar is now above that strip and both the top bar and the stage include `--safe-top`; the corner buttons work on short screens too.
- **Durak toss limit fixed.** A bout used to recalculate its attack limit from the defender’s shrinking hand after every cover, so a defender who started with three cards could block the third toss after covering one. The limit is now taken from the defender’s hand **at the start of the bout** (and capped at six; opening up to five). The medium bot’s multi-card toss was also fixed to stay within one rank. The hint now explains when the bout limit is reached.
- **Live throw in Durak.** Click/tap a hand card or drag it onto the table — it attacks immediately. After the first throw, suitable cards of the same rank glow softly; toss them one click at a time. **Done** appears for the attacker once everything is covered, **Take** — for the defender. There are no other move buttons. An invalid card stays in hand and shakes.
- **Direct defence and passing on.** Drag a hand card onto a specific attack, or click a card (it rises and valid targets glow) and then click the attack. A card that beats exactly one open attack covers it in one click. In transferable Durak, drag/click a same-rank card onto an open attack before any card is covered.
- **Pagon.** If your very last card is a **six**, you leave the game with a *pagon*. It is a yard shame-stamp on whoever is left as the fool: the result card shows a red “ПАГОН / PAGON” seal, the fool gets a message, bots comment on it, the winner gets a small coin bonus and progress towards the “Pagon Slinger” / “Pagon Legend” achievements. A player who leaves early with a six is marked too.
- **Bots actually talk.** Banter is lively: short cooldowns, high trigger chances and a per-bot ring buffer against repeated lines. Lines cover attack, defence, passing on, taking, passing, trumps, low cards, leaving, losing and pagon. Key events fire almost every time. The phrase pool is local JSON with paired RU/EN variants; the tone is deliberately rough and crude.
- **Readable cards.** A four-colour deck makes suits unmistakable: spades are dark, clubs green, diamonds blue, hearts red. Hand cards are about a fifth larger on desktop and mobile, corner indices and pips are bigger, and the hand automatically overlaps cards when a large cardScale would push them off-screen — the cards themselves are never shrunk.
- **Three yard photo tables, plus classic green baize by hand.** Windowsill, Stairs and Floor are the yard defaults. **Random** is the default and picks only among these three photos, avoiding a repeat; it can never choose green. **Green baize** is an optional manual table in Settings for Durak, Poker and Spider Solitaire alike — it applies immediately when picked by hand and is never included in Random.
- **A simpler yard UI.** Compact opponent pills with name, card count, turn indicator and speech bubbles; a photo table in the centre; a free fan of large cards; minimal settings/exit icons in the corners. No service logs, no half-screen room IDs, no casino badges.
- **Separate interface and card scales.** Interface 80–140%, cards 80–150%; both apply live and persist locally. In a big-cardScale fan the hand adds overlap to stay within the screen.
- **English / Русский, automatic detection.** First launch follows the system locale (anything non-Russian → English); you can pin Auto, English or Русский. Menus, rules, results, settings, network errors and bot lines are translated.
- **Statistics and the yard book.** A new **Statistics** section in the main menu (also `padik.profile.v1` in localStorage) shows **yard rubles** — fictional in-game money, not real and not withdrawable — games, wins, losses, current/best streak, per-mode results, pagon counts and **12 yard achievements** with custom hand-drawn vector badges. Wins pay yard rubles: 120 for Durak, 150 for Hold’em, +80 for each Master bot at the table, +60 for a pagon win, and a small streak bonus. Each achievement pays extra and has a deliberately high threshold.
- **Lobby scroll fix.** The lobby content now scrolls inside its own area with a visible scrollbar, while the mobile **Start game** bar is pinned to the screen edge. Previously it followed the scroll and covered the bot list, so only Vasyan could be clicked on short screens; now Sergey and Master can be added normally.
- **About and support.** “About the game” (and the top-right info icon) shows the description, the developer **INV.LVL**, rules and a **Support the project** modal with BTC and USDT TRC-20 wallets, one-click copy, “Copied” feedback and a network warning. Addresses are listed below.
- **New custom icons.** Fanned ace of spades and ace of hearts on stairwell green: Windows `.ico` for the executable, installer and shortcuts, Android legacy and adaptive icons (foreground/background plus round variant) and the favicon all come from the same vector artwork. No default Tauri icon remains.
- **Poker in the same yard style.** Photo tables, compact opponents with bubbles, a large free hand and minimal controls. The no-limit Hold’em engine is unchanged; hand and tournament results are bilingual.
- **Menu music.** **“Night Window” by mossycairn85** (2:42, 128 kbps) loops in the start menu only, fades in/out and pauses outside the menu. It has its own switch and volume; if autoplay is blocked it starts on the first click or key. The track is bundled locally.

### Screens

| Start menu (EN) | Statistics and achievements (EN) |
| --- | --- |
| ![Start menu](docs/screenshots/v1a/en/menu.png) | ![Statistics](docs/screenshots/v1a/en/profile.png) |

| Settings | About the game | Support / donations |
| --- | --- | --- |
| ![Settings](docs/screenshots/v1a/en/settings.png) | ![About](docs/screenshots/v1a/en/about.png) | ![Support](docs/screenshots/v1a/en/support.png) |

| Durak: desktop | Durak: mobile | Poker: desktop |
| --- | --- | --- |
| ![Durak desktop](docs/screenshots/v1a/en/durak.png) | ![Durak mobile](docs/screenshots/v1a/en/durak-mobile.png) | ![Poker desktop](docs/screenshots/v1a/en/poker.png) |

| Poker: mobile | Game picker | Lobby |
| --- | --- | --- |
| ![Poker mobile](docs/screenshots/v1a/en/poker-mobile.png) | ![Picker](docs/screenshots/v1a/en/picker.png) | ![Lobby](docs/screenshots/v1a/en/lobby.png) |

| Rules: Durak and pagon | Rules: luck | Support on mobile |
| --- | --- | --- |
| ![Rules Durak](docs/screenshots/v1a/en/rules-durak.png) | ![Rules luck](docs/screenshots/v1a/en/rules-luck.png) | ![Support mobile](docs/screenshots/v1a/en/support-mobile.png) |

| Spider Solitaire: desktop | Spider Solitaire: mobile |
| --- | --- |
| ![Spider Solitaire desktop](docs/screenshots/v1a/en/solitaire.png) | ![Spider Solitaire mobile](docs/screenshots/v1a/en/solitaire-mobile.png) |

### Games and rules

- **Podkidnoy Durak.** 24, 36 or 52 cards; 2–6 players; trumps; optional passing on. Lowest trump leads first, or lowest card if nobody has a trump. The Rust engine validates every move. The game uses the yard **pagon** rule described below.
- **No-limit Texas Hold’em.** 2–6 players; stack 1,000; blinds 10/20 rising every 8 hands; dealer rotation; pre-flop, flop, turn, river; side pots; standard five-card hand evaluation; elimination and tournament standings. Hand results are delivered in both languages.
- **Spider Solitaire.** Single player, 104 cards, 10 columns and a stock of 50. Difficulty: 1, 2 or 4 suits. Build descending same-suit runs K→A; a finished run disappears into a foundation, eight completed runs win. Any card or valid run may go into an empty column; a new stock row can only be dealt when no column is empty. Built as a local pure-TypeScript game engine on the shared Padik photo-table screen.
- **Luck.** 0–15%, default 7%, for people and bots alike. In Durak it may give a Joker that beats any card; in Hold’em it may replace the weakest hole card only with a stronger card and never breaks a made pair.
- **Bots.** Vasyan (easy), Seryoga (medium), Master (hard), plus an optional adaptive risk mode. Poker bots estimate equity by Monte-Carlo. Bot phrases are generated on the host and include both languages so every client shows its own.

### Controls in Durak

| I want to… | What to do |
| --- | --- |
| Attack / lead | Click or tap a hand card. It leaves for an attack immediately. You can also drag it up onto the table. |
| Toss another card | Once every attack is covered and it is your turn again, softly highlighted cards of the right rank leave with a single click. **Done** closes the round. |
| Cover an attack | Drag a hand card onto a specific attack, or click a hand card (it rises and valid attacks glow) then click the attack. If a card beats exactly one open attack, one click covers it right away. |
| Pass the attack on | Before any card is covered, drag a same-rank card onto an open attack or click it and use the highlighted target. Only in transferable Durak. |
| Take the table | Press **Take**. Shown only to the defender while the round is not fully covered. |
| Finish the round | Press **Done**. Shown only to the attacker once every attack is covered. |

Only **Done** and **Take** exist as move buttons. Invalid cards shake in hand.

### Controls in Spider Solitaire

| I want to… | What to do |
| --- | --- |
| Pick up cards | Click a face-up card. It and everything below it must form a descending same-suit run (or be a single card). The picked run lights up. |
| Move the run | Click a valid column: an empty one, or its bottom card must be exactly one rank higher. Suit of the target does not matter. |
| Deal from the stock | Click the face-down stock (or the “Stock · Deal” area) or press Enter/Space on it. One face-up card goes to each column. Not allowed while any column is empty. |
| Undo / new game | Buttons in the toolbar. Difficulty buttons start a new 1-, 2- or 4-suit game immediately. |
| Win | Assemble eight K→A same-suit runs; each disappears into the foundation. A win screen offers another deal or returning to the menu. |

A shorter help card is also available from the ⓘ button on the Spider screen. The game counts moves, shows stock count and completed runs, and tells you when the stock is empty, a column blocks a deal, or the table has no legal moves left.

### Pagon rule

In Durak, if the card that empties a player’s hand is a **six**, that player leaves “on a six” and hangs a **pagon** on the fool. It does not change who wins, but it is the yard’s highest-grade mockery:

- The result card gets a red six-seal, **“ПАГОН / PAGON”**, and an explanation of who got it.
- Bots have their own pagon phrases, so a bot leaving on a six will tell you all about it.
- The winner gets **+60 ₽** and a step towards two achievements. If you are the fool with a pagon, the Statistics page counts it under “pagons received”.
- A player who finishes early with a six in a 3+ player game is marked with a small six-stamp next to their seat while the game continues.

### Yard rubles, statistics and achievements

The Statistics screen is opened from the main menu footer. Everything is stored locally in `padik.profile.v1` and does not sync between devices.

- **Wallet:** yard rubles. They are fictional in-game money; there is no cash-out. A win pays 120 ₽ in Durak or 150 ₽ in Hold’em, +80 ₽ for every Master bot at the table, +60 ₽ for a pagon win and 15 ₽ per win in the current streak after the first (at most ten bonuses).
- **Stats:** games, wins, losses, current/best win streak, Durak and Hold’em games/wins, pagons hung/received.
- **Achievements:** 12 badges with hand-drawn vector icons, progress bars, unlock dates and coin rewards. They are intentionally hard: ten Master wins only earn the seeds.

| Achievement | Requirement | Reward |
| --- | --- | --- |
| Bag of Seeds | Win 10 games with the Master at the table | 700 ₽ |
| Pack of Cigarettes | Win 30 games with the Master at the table | 2,000 ₽ |
| Bottle of Beer | Win 7 games in a row | 1,200 ₽ |
| Pagon Slinger | Finish 3 winning Durak games on a six | 1,500 ₽ |
| Pagon Legend | Hang a pagon 10 times | 5,000 ₽ |
| Yard King | Win 100 games in either game | 10,000 ₽ |
| Poker Instinct | Win 15 Hold’em tournaments | 2,500 ₽ |
| Stairwell Veteran | Play 100 Durak games, any result | 2,500 ₽ |
| Fool Emeritus | Be left as the fool 25 times | 500 ₽ |
| Table General | Win 5 games with 4+ players and at least two Masters | 3,500 ₽ |
| All or Nothing | Win a Hold’em tournament after going all-in | 3,000 ₽ |
| Yard Oligarch | Hold 25,000 yard rubles at once | 7,500 ₽ |

Achievement rewards are added to the wallet immediately when unlocked. The result screen shows the win reward and every newly unlocked badge with its payout.

### Settings

| Setting | Options | What it changes |
| --- | --- | --- |
| Language | Auto · English · Русский | Interface, rules, results and bot lines |
| Table | Random · Windowsill · Stairs · Floor · Green baize | Shared by Durak, Poker and Spider Solitaire. Random uses only the three photos; green is manual-only. Applies immediately. |
| Interface scale | 80–140%, step 5 | Text, menus, buttons, labels, bubbles, settings |
| Card scale | 80–150%, step 5 | Playing cards only (hand, table, deck) |
| Bot banter | on / off | Hides bot bubbles |
| Menu music | on / off + volume 0–100% | “Night Window” in the start menu |
| Interface sounds | on / off | Clicks, card throws, chips, luck |

Preferences live in `padik.settings.v1`, nickname in `padik.playerName`, previous table in `padik.lastTable`. Nothing is uploaded.

### Music, icons and assets

- **Night Window — mossycairn85.** 2:42, 128 kbps MP3, looped with a smooth fade. Bundled as `src/assets/music/night-window.mp3`.
- **Table photos:** `src/assets/tables/windowsill.jpg`, `stairs.jpg`, `floor.jpg`.
- **Icons:** vector sources in `src-tauri/icons/src/`. `node scripts/render-icons.mjs` renders the 1024 px master and Android layers; `npx tauri icon src-tauri/icons/src/padik-icon-manifest.json` regenerates the Windows `.ico`, PNG sizes and Android mipmaps/adaptive layers. The Android manifest also uses the adaptive round icon. `public/favicon.svg` is the same artwork.
- The track and reference images are included in the project by the author; the MIT licence covers source code and documentation, not these third-party creative assets.

### Support the project

Optional — the game is fully playable without donating. In the app: **About → Support the project**. The same wallets:

- **BTC (Bitcoin):** `bc1q2ka70s4vtmrskandqj8l4d6n3kdxyxa7kf3wf7`
- **USDT (Tether USD, TRC-20):** `TUjY9p6oxKmeCQwNZwMfHqHdXuabaHpgT7`

Use only **BTC** for the first address and **USDT on TRC-20** for the second. Transfers from other networks will not arrive. Thank you! — **INV.LVL**

### Quick start

**Windows**

- [Padik-1.0.1A-Windows-Setup.exe](release/Padik-1.0.1A-Windows-Setup.exe) — NSIS installer with the custom icon.
- [Padik-1.0.1A-Windows-Portable.exe](release/Padik-1.0.1A-Windows-Portable.exe) — portable executable, no installation.
- [QUICKSTART.txt](release/QUICKSTART.txt) — short bilingual getting-started note.
- [SHA256SUMS.txt](release/SHA256SUMS.txt) — checksums of the release files.

**Android**

- [Padik-1.0.1A-Android-arm64.apk](release/Padik-1.0.1A-Android-arm64.apk) — arm64-v8a, minSdk 24, targetSdk 37, signed release APK (legacy + adaptive Padik icon).
- Built and verified locally with `apksigner` and `aapt2`.
- **Android runtime note:** this environment has no working hardware-accelerated emulator, so the Android APK was not launched on an emulator or a physical device here. Windows flows were tested in a real Tauri WebView; Android packaging, signature and launcher resources were verified statically. Treat the APK as a signed release build that has not been device-tested in this environment.

### Build from source

Requirements: Node.js 20+ (tested with 24.21), npm, Rust stable (tested with 1.98), Tauri CLI 2 (via `npm install`), WebView2 on Windows. Build Windows and Android sequentially: both invoke `npm run build` and recreate `dist/`.

```bash
npm install
npm run app:dev        # Tauri dev application
npm run check          # svelte-check
npm run build          # Vite production bundle
cd src-tauri && cargo test --lib
cd .. && npx tauri build --bundles nsis
```

The NSIS installer appears in `src-tauri/target/release/bundle/nsis/`; `src-tauri/target/release/app.exe` is the portable build. For Android (PowerShell; adjust SDK paths):

```powershell
$env:ANDROID_HOME='C:\Users\you\AppData\Local\Android\Sdk'
$env:ANDROID_SDK_ROOT=$env:ANDROID_HOME
$env:NDK_HOME="$env:ANDROID_HOME\ndk\30.0.16248370"
$env:JAVA_HOME='C:\Program Files\Android\Android Studio\jbr'
$env:PATH="$env:JAVA_HOME\bin;$env:ANDROID_HOME\platform-tools;$env:ANDROID_HOME\cmdline-tools\bin;$env:PATH"
npx tauri android build --apk --ci --target aarch64
```

The APK is produced at `src-tauri/gen/android/app/build/outputs/apk/universal/release/app-universal-release.apk`. The release keystore is deliberately **not committed**; create your own keystore and `src-tauri/gen/android/keystore/keystore.properties` for a fork (or use a debug build).

### Tests

- **Rust:** `35 passed; 0 failed` with `cargo test --lib`. Covers card comparison, Durak attack/defence/transfer/take, the bout-capacity regression (a defender’s opening hand, not their shrinking hand), finishing, pagon, rematch, poker evaluation, side pots, tournament finishing, lobby validation, snapshot privacy, bot games, legal bot tosses and the bilingual banter pool.
- **Frontend:** `svelte-check` reports **0 errors** (some non-blocking outdated-directive/a11y warnings). 
- **Smoke E2E:** [`scripts/e2e-v1a.mjs`](scripts/e2e-v1a.mjs) — **26/26** checks against Tauri dev over CDP: music attach/loop/switch/fade, Statistics opening with 12 achievements, About with INV.LVL, exact BTC/USDT addresses and copy feedback, zoom, EN/RU switch, settings showing all five tables, Spider Solitaire opening on the shared yard photo table with 10 columns / 54 tableau cards / 50 stock and stock deal + undo, photo table, larger hand cards, no legacy move buttons, immediate card response, mobile bounds, and settings/exit buttons staying clickable under a 28 px `--safe-top` inset. Run the app with `WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS='--remote-debugging-port=9222 --remote-allow-origins=*'`, then `node scripts/e2e-v1a.mjs`.
- **Manual/automated live pass:** click and drag attacks, drag defence, one-click auto-cover, toss, Done/Take, a full Durak win with the yard-ruble and achievement payout, pagon result UI via a temporary test snapshot, a multi-bot table with ten distinct bot lines in one game, the lobby scroll fix on a 640 px-tall mobile viewport (all three bots added), Spider Solitaire face-down deal, legal click-move and undo, and the phone-safe-area click test. Also verified that random Solitaire opens cycle through windowsill / stairs / floor (eight openings, all three photos, never green), and that green baize appears only after it is picked manually in Settings (for Durak, Poker and Solitaire alike). The solitaire engine was additionally checked in Node: 104 unique cards per difficulty, 8 copies of every rank, 54/50 split, face-down stock, legal/illegal moves and K→A run removal with eight-run win. Older pre-1.0.1A scripts are under `scripts/legacy/` for historical reference only.
- **Screenshots:** [`scripts/capture-v1a.mjs`](scripts/capture-v1a.mjs) regenerates both the English and Russian sets.

### Project structure

```text
src/
  App.svelte                  screen routing, modals, reconnect banner
  app.css                     design tokens, modals, independent zoom rules
  assets/
    scene.jpg                 start-menu backdrop
    music/night-window.mp3    menu track
    tables/{windowsill,stairs,floor}.jpg
  lib/
    state.svelte.ts           app state, settings, language, table picker, network
    profile.svelte.ts         yard-ruble wallet, stats, achievement settlement
    achievements.ts           12 achievement definitions and thresholds
    solitaire.ts              pure Spider Solitaire rules (deal, moves, runs, stock, undo-friendly snapshots)
    i18n.ts                   language detection, error translations
    tables.ts, sound.ts, format.ts, types.ts
    components/
      MenuScreen.svelte       start menu, nickname, Statistics/About entry points
      ProfileModal.svelte     wallet, stats, achievement cards
      AchievementIcon.svelte  12 hand-drawn vector badges
      SettingsModal.svelte, AboutModal.svelte, MusicPlayer.svelte
      GamePicker.svelte, LobbyScreen.svelte
      DurakTable.svelte       live-throw Durak, pagon result, rewards
      PokerTable.svelte       photo-table Hold’em, rewards
      SolitaireScreen.svelte  Spider Solitaire on the shared photo tables + help/win overlays
      PlayingCard.svelte      four-colour cards with scalable hand sizes
      GameTopBar.svelte, RulesModal.svelte, ToastHost.svelte, ...
src-tauri/
  src/game_core/durak.rs      Durak engine (pagon, bout capacity, last-played rank)
  src/game_core/poker.rs      Hold’em engine (bilingual hand results)
  src/game_core/banter.json   paired RU/EN bot phrase pools (incl. pagon)
  src/game_core/session.rs    local session, bot turns, chatty banter scheduler
  src/game_core/bot_ai.rs, poker_ai.rs
  src/net/                    WebSocket protocol and LAN host
  src/lib.rs                  Tauri commands
  icons/src/                  vector icon master, Android layers, manifest
  gen/android/                Android project (keystore excluded)
scripts/                      capture/e2e/render-icons for 1.0.1A + legacy
docs/screenshots/v1a/en|ru/   English and Russian screenshot sets
release/                      Windows/Android binaries, quick start, checksums
```

### Technical notes

- **Stack:** Tauri 2.13, Rust, Svelte 5 runes, TypeScript, Vite 6.
- **Networking:** the host runs an authoritative WebSocket table on the local network. Wi‑Fi or a phone hotspot; **Bluetooth is deliberately not used**. Snapshots are personal: no private cards leak. Reconnecting clients keep their seat and hand.
- **Scaling and readability:** the root UI uses CSS `zoom`; cards compute their own unit from `--card-ratio = cardScale / uiScale`. The mobile hand measures available width and increases card overlap instead of shrinking cards. A four-colour deck plus larger corners/pips addresses suit recognition. Modals use relative overlays so they stay inside the viewport at 80–140%. **Random tables** sample only `RANDOM_TABLE_NAMES` (the three photos); green baize lives in `TABLE_IMAGES.green` and is reachable only through manual selection.
- **Pagon and achievement data** are part of the snapshot/profile layer in Rust/TypeScript; the phrase pool is local JSON. Bot lines and hand results travel in both languages.
- **Fonts** (Oswald, Manrope, Russo One) are bundled via Fontsource; no network is needed to render the UI.

### Licence

Source code and documentation: [MIT License](LICENSE). Bundled third-party reference images, the track “Night Window” by mossycairn85 and third-party fonts remain their authors’ assets and are not relicensed by MIT.

---

<a id="русский"></a>

## Русский

**Падик 1.0.1A** — карточные игры «для своих»: подкидной дурак, безлимитный техасский холдем и классический **пасьянс «Паук»** с атмосферой подъездного стола. Windows и Android, игра по локальной сети, без аккаунтов, сервера и обязательного интернета. Русские скриншоты этого раздела лежат в [`docs/screenshots/v1a/ru`](docs/screenshots/v1a/ru); английский раздел выше использует собственный набор в [`docs/screenshots/v1a/en`](docs/screenshots/v1a/en).

### Что нового в 1.0.1A

- **Пасьянс «Паук».** Классический одиночный пасьянс на 104 картах: 10 столбцов, в первых четырёх по 6 карт, в остальных по 5, в колоде 50 карт. Выбери последовательность одной масти от старшей к младшей, кликни подходящий столбец — карта или последовательность ляжет на следующую по старшинству. «Сдать» добавляет по одной карте в каждый столбец; есть отмена хода, сложность 1 / 2 / 4 масти, сбор K→A в основание и победа после восьми собранных последовательностей. Пасьянс играется **на тех же фото-столах Падика и в том же тёмно-янтарном интерфейсе**, что Дурак и холдем; свои у него только подсказки, справка и экран победы. Сеть и боты не нужны.
- **Переписан дворовый трёп ботов.** Теперь боты базарят как положено: уличный жаргон 90-х, феня, карточные подколы, гонор и немного матерка (рус: «бля», «нахер», «пиздец»; в английском тон передан через “damn”, “screwed” и т.п.). Реплики короткие, по ситуации и разные, а не плоские приветствия. Около 60 новых фраз на атаку, отбой, перевод, взятие, пас, козыри, мало карт, выход, проигрыш и пагон. Матерок можно полностью отключить переключателем **«Трёп ботов»**.
- **Починены верхние кнопки на мобильном.** На телефонах с верхним safe-area отступом полоса соперников могла наезжать на кнопки настроек и выхода и перехватывать нажатия. Теперь верхняя панель игры лежит поверх этой полосы, а панель и сцена учитывают `--safe-top`; кнопки по углам работают и на невысоких экранах.
- **Исправлен лимит подкидывания в Дураке.** Лимит атак в коне раньше пересчитывался по уменьшающейся руке защитника после каждого отбоя: защитник с тремя картами на старте мог отбить первый заход и не получить второй/третий. Теперь лимит берётся по руке защитника **на начало коня** (не больше шести атак; первый заход — до пяти). Заодно починил среднего бота: он больше не пытается подкинуть карты разных достоинств одним пакетом. Подсказка сообщает, когда лимит коня исчерпан.
- **Живой бросок в Дураке.** Клик/тап по карте в руке или перетаскивание на стол — сразу атака. После первого броска подходящие карты того же достоинства мягко подсвечиваются, каждая докидывается одиночным кликом. **«Бито»** появляется у атакующего, когда всё покрыто, **«Забрать»** — у защищающегося. Других кнопок хода нет. Невалидная карта остаётся в руке и вздрагивает.
- **Прямой отбой и перевод.** Перетащи карту из руки на конкретную атаку или кликни карту (она приподнимается, валидные цели подсвечиваются), затем кликни атаку. Карта, бьющая ровно одну открытую атаку, кроет её одним кликом. В переводном Дураке до начала отбоя перетащи/кликни карту того же достоинства на открытую атаку.
- **Пагон.** Если твоя самая последняя карта — **шестёрка**, ты уходишь «на шестёрке» и вешаешь **пагон** на оставшегося в дураках. Это не меняет победителя, но это главная дворовая издёвка: на карточке результата появляется красная печать «6 · ПАГОН / PAGON», дураку объясняют, что произошло, боты комментируют, победитель получает небольшой бонус дворовых рублей и прогресс к ачивкам «Пагонщик» / «Легенда пагона». Если игрок выходит на шестёрке раньше окончания партии (3+ игроков), у его места появляется шестёрка-клеймо.
- **Боты реально болтают.** Короткий кулдаун, высокие шансы срабатывания и кольцевой буфер против повторов. Реплики есть на атаку, отбой, перевод, взятие, пас, козыри, мало карт, выход, проигрыш и пагон. Ключевые события звучат почти всегда. Пул фраз — локальный JSON с парными вариантами RU/EN; тон намеренно грубый и быдловатый.
- **Читаемые карты.** Четырёхцветная колода: пики тёмные, трефы зелёные, бубны синие, червы красные — масть видно сразу. Карты в руке примерно на пятую часть крупнее на десктопе и телефоне, угловые индексы и пипсы больше. При большом `cardScale` веер сам увеличивает перекрытие карт, а не уменьшает их.
- **Три подъездных фото-стола и зелёное сукно только вручную.** Подоконник, Ступеньки и Пол — родные дворовые столы. **Случайный** — по умолчанию и выбирает только из этих трёх фото, стараясь не повторять предыдущий стол; зелёное сукно в случайный никогда не попадает. **Зелёное сукно** — необязательный ручной выбор в настройках для Дурака, покера и «Паука»; применяется сразу при ручном выборе и в Random не участвует.
- **Простой дворовый интерфейс.** Компактные метки соперников с именем, числом карт, индикатором хода и облачками реплик; фотография стола в центре; свободный веер крупных карт; минимальные иконки настроек и выхода по углам. Без служебных лент, ID комнаты на пол-экрана и казиношных бейджей.
- **Раздельные масштабы.** Интерфейс 80–140%, карты 80–150%; оба применяются сразу и сохраняются. На узком экране веер при крупных картах увеличивает перекрытие, чтобы остаться в границах.
- **English / Русский с автоопределением.** Первый запуск следует системной локали (не русская → английский); в настройках можно закрепить Авто, English или Русский. Переведены меню, правила, результаты, настройки, сетевые ошибки и реплики ботов.
- **Статистика и дворовая книжка.** Новый раздел **«Статистика»** в главном меню (локально, `padik.profile.v1` в localStorage) показывает **дворовые рубли** — игровые деньги, не настоящие и не выводятся, — игры, победы, поражения, текущую/лучшую серию, результаты по играм, счёт пагонов и **12 дворовых ачивок** с нарисованными векторными значками. За победу платят: 120 ₽ за Дурака, 150 ₽ за холдем, +80 ₽ за каждого «Мастера» за столом, +60 ₽ за победу с пагоном и небольшой бонус за серию. Каждая ачивка добавляет свои рубли и требует многого: десять побед над «Мастером» — это только пачка семок.
- **Исправлен скролл лобби.** Содержимое лобби теперь прокручивается в собственной области с видимым скроллбаром, а мобильная плашка **«Раздать карты»** закреплена у нижнего края экрана. Раньше она ехала вместе со списком и перекрывала карточки ботов, из-за чего на невысоком экране получалось выбрать только Васяна. Теперь Серёгу и Мастера можно добавить нормально.
- **«Об игре» и поддержка.** Пункт «Об игре» (и иконка информации справа сверху) показывает описание, разработчика **INV.LVL**, правила и модалку **«Поддержать проект»** с кошельками BTC и USDT TRC-20, копированием в один клик, подтверждением «Скопировано» и предупреждением о сети. Адреса также продублированы ниже.
- **Новые иконки.** Веер из туза пик и туза червей на подъездной зелени: `.ico` для exe, установщика и ярлыков Windows, обычные и адаптивные иконки Android (foreground/background и круглая версия), favicon — всё из одной векторной картинки. Стандартной иконки Tauri больше нет.
- **Покер в том же стиле.** Фото-столы, компактные соперники с облачками, крупная свободная рука, минимум элементов. Движок безлимитного холдема не менялся; результаты раздач и турниров — на двух языках.
- **Музыка меню.** **«Night Window» — mossycairn85** (2:42, 128 кбит/с) зациклен в стартовом меню, плавно появляется и затухает, на остальных экранах стоит на паузе. Свой переключатель и громкость; если автозапуск заблокирован, музыка стартует с первого клика или клавиши. Трек встроен в приложение.

### Экраны

| Стартовое меню (RU) | Статистика и ачивки (RU) |
| --- | --- |
| ![Стартовое меню](docs/screenshots/v1a/ru/menu.png) | ![Статистика](docs/screenshots/v1a/ru/profile.png) |

| Настройки | Об игре | Поддержка / донаты |
| --- | --- | --- |
| ![Настройки](docs/screenshots/v1a/ru/settings.png) | ![Об игре](docs/screenshots/v1a/ru/about.png) | ![Поддержка](docs/screenshots/v1a/ru/support.png) |

| Дурак: десктоп | Дурак: телефон | Покер: десктоп |
| --- | --- | --- |
| ![Дурак десктоп](docs/screenshots/v1a/ru/durak.png) | ![Дурак телефон](docs/screenshots/v1a/ru/durak-mobile.png) | ![Покер десктоп](docs/screenshots/v1a/ru/poker.png) |

| Покер: телефон | Выбор игры | Лобби |
| --- | --- | --- |
| ![Покер телефон](docs/screenshots/v1a/ru/poker-mobile.png) | ![Выбор игры](docs/screenshots/v1a/ru/picker.png) | ![Лобби](docs/screenshots/v1a/ru/lobby.png) |

| Правила: Дурак и пагон | Правила: фарт | Поддержка на телефоне |
| --- | --- | --- |
| ![Правила Дурака](docs/screenshots/v1a/ru/rules-durak.png) | ![Правила фарта](docs/screenshots/v1a/ru/rules-luck.png) | ![Поддержка на телефоне](docs/screenshots/v1a/ru/support-mobile.png) |

| Пасьянс «Паук»: десктоп | Пасьянс «Паук»: телефон |
| --- | --- |
| ![Пасьянс «Паук» десктоп](docs/screenshots/v1a/ru/solitaire.png) | ![Пасьянс «Паук» телефон](docs/screenshots/v1a/ru/solitaire-mobile.png) |

### Игры и правила

- **Подкидной дурак.** 24, 36 или 52 карты; 2–6 игроков; козырь; переводной режим. Первым ходит игрок с младшим козырем, иначе — с младшей картой. Движок на Rust проверяет каждый ход. В игре действует дворовое правило **пагона**.
- **Безлимитный техасский холдем.** 2–6 игроков; стек 1 000; блайнды 10/20, растущие каждые 8 раздач; смена дилера; префлоп, флоп, тёрн, ривер; сайд-поты; оценка стандартных пятикарточных комбинаций; выбывание и итоги турнира. Результаты раздач приходят на двух языках.
- **Пасьянс «Паук».** Один игрок, 104 карты, 10 столбцов и колода из 50 карт. Сложность: 1, 2 или 4 масти. Собирай последовательности одной масти от короля до туза; готовая последовательность уходит в основание, восемь собранных — победа. В пустой столбец можно положить любую карту или готовую последовательность; сдавать новую строку можно только когда пустых столбцов нет. Движок — чистый TypeScript, а экран играется на общих фото-столах Падика.
- **Фарт.** 0–15%, по умолчанию 7%, для людей и ботов. В Дураке может дать Джокера, бьющего любую карту; в холдеме — заменить слабейшую карманную карту только на более сильную и не ломая готовую пару.
- **Боты.** Васян (лёгкий), Серёга (средний), Мастер (сложный) и опциональный адаптивный риск. В покере боты оценивают эквити методом Монте-Карло. Реплики генерируются на хосте сразу на двух языках, и каждый клиент показывает свой.

### Управление в Дураке

| Что хочу | Что делать |
| --- | --- |
| Сходить / подкинуть первым | Кликни или тапни карту в руке — она сразу уйдёт в атаку. Можно перетащить её вверх на стол. |
| Подкинуть ещё | Когда все атаки покрыты и снова твой ход, мягко подсвеченные карты нужного достоинства уходят одиночным кликом. **«Бито»** закрывает кон. |
| Покрыть атаку | Перетащи карту из руки на конкретную атаку либо кликни карту в руке (она приподнимется, валидные атаки подсветятся), затем кликни атаку. Если карта бьёт ровно одну открытую атаку, одиночный клик кроет её сразу. |
| Перевести ход | До начала отбоя перетащи или выбери карту того же достоинства на открытую атаку. Только в переводном режиме. |
| Забрать стол | Нажми **«Забрать»**. Видно только защищающемуся, пока стол не покрыт полностью. |
| Закрыть кон | Нажми **«Бито»**. Видно только атакующему, когда все атаки покрыты. |

Других кнопок хода нет — только **«Бито»** и **«Забрать»**. Невалидная карта остаётся в руке и вздрагивает.

### Управление в пасьянсе «Паук»

| Что хочу | Что делать |
| --- | --- |
| Поднять карты | Кликни открытую карту. Она и всё, что под ней, должны быть последовательностью одной масти от старшей к младшей (или одна карта). Выбранная группа подсветится. |
| Перенести группу | Кликни подходящий столбец: пустой или с нижней картой ровно на единицу старше. Масть цели не важна. |
| Сдать карты | Кликни закрытую колоду (или область «Колода · Сдать»), либо Enter/Пробел на ней. По одной открытой карте в каждый столбец. Нельзя, пока есть пустой столбец. |
| Отменить ход / новая игра | Кнопки на панели. Кнопки сложности сразу начинают новую игру в 1, 2 или 4 масти. |
| Победа | Собери восемь последовательностей K→A одной масти; каждая исчезает в основание. Экран победы предложит ещё раздачу или выход в меню. |

Краткая справка также открывается кнопкой ⓘ на экране «Паука». Игра считает ходы, показывает остаток колоды и число собранных последовательностей, подсказывает, когда колода пуста, пустой столбец блокирует сдачу или ходов больше не осталось.

### Правило пагона

В Дураке, если карта, опустошившая руку игрока, — **шестёрка**, он уходит «на шестёрке» и вешает **пагон** на дурака. Победитель от этого не меняется, но это главная дворовая издёвка:

- На карточке результата появляется красная печать с шестёркой, **«6 · ПАГОН / PAGON»**, и объяснение, кому пагон.
- У ботов есть отдельные фразы про пагон: бот, ушедший на шестёрке, всё тебе расскажет.
- Победитель получает **+60 ₽** и шаг к двум ачивкам. Если в дураках с пагоном остался ты, в «Статистике» это учтётся как «пагон получил».
- В партии на 3+ игроков тот, кто вышел на шестёрке раньше окончания, получает маленькую шестёрку-клеймо у своего места, пока игра продолжается.

### Дворовые рубли, статистика и ачивки

Раздел «Статистика» открывается из футера главного меню. Всё хранится локально в `padik.profile.v1` и не синхронизируется между устройствами.

- **Кошелёк:** дворовые рубли. Это вымышленные игровые деньги; вывода нет. За победу платят 120 ₽ в Дураке или 150 ₽ в холдеме, +80 ₽ за каждого «Мастера» за столом, +60 ₽ за победу с пагоном и по 15 ₽ за каждую победу в текущей серии после первой (не больше десяти бонусов).
- **Статистика:** игры, победы, поражения, текущая/лучшая серия побед, игры и победы в Дураке и холдеме, пагоны повешенные и полученные.
- **Ачивки:** 12 значков с нарисованными векторными иконками, полосами прогресса, датами получения и наградой в рублях. Пороги намеренно высокие: десять побед над «Мастером» — это только пачка семок.

| Ачивка | Условие | Награда |
| --- | --- | --- |
| Пачка семок | Победить в 10 партиях с «Мастером» за столом | 700 ₽ |
| Пачка сигарет | Победить в 30 партиях с «Мастером» за столом | 2 000 ₽ |
| Бутылка пива | Выиграть 7 партий подряд | 1 200 ₽ |
| Пагонщик | Завершить 3 победные партии в Дураке на шестёрке | 1 500 ₽ |
| Легенда пагона | Повесить пагон 10 раз | 5 000 ₽ |
| Король двора | Выиграть 100 партий в любую игру | 10 000 ₽ |
| Покерное чутьё | Выиграть 15 турниров по холдему | 2 500 ₽ |
| Старожил подъезда | Сыграть 100 партий в Дурака с любым исходом | 2 500 ₽ |
| Почётный дурак | Остаться в дураках 25 раз | 500 ₽ |
| Генерал стола | Выиграть 5 партий, где 4+ игрока и минимум двое — «Мастера» | 3 500 ₽ |
| Всё или ничего | Выиграть турнир по холдему, сходив хотя бы раз ва-банк | 3 000 ₽ |
| Дворовый олигарх | Накопить 25 000 дворовых рублей разом | 7 500 ₽ |

Награда за ачивку добавляется в кошелёк сразу при открытии. На экране результата видны награда за победу и все новые ачивки с суммами.

### Настройки

| Настройка | Варианты | Что меняет |
| --- | --- | --- |
| Язык | Авто · English · Русский | Интерфейс, правила, результаты, реплики ботов |
| Стол | Случайный · Подоконник · Ступеньки · Пол · Зелёное сукно | Общий для Дурака, покера и «Паука». Random выбирает только три фото; зелёное сукно — вручную. Применяется сразу. |
| Масштаб интерфейса | 80–140%, шаг 5 | Текст, меню, кнопки, метки, облачка, настройки |
| Масштаб карт | 80–150%, шаг 5 | Только игровые карты (рука, стол, колода) |
| Трёп ботов | вкл / выкл | Скрывает облачка реплик |
| Музыка меню | вкл / выкл + громкость 0–100% | «Night Window» в стартовом меню |
| Звуки интерфейса | вкл / выкл | Клики, бросок карты, фишки, фарт |

Настройки хранятся в `padik.settings.v1`, позывной — в `padik.playerName`, предыдущий стол — в `padik.lastTable`. Никуда не отправляются.

### Музыка, иконки и ассеты

- **Night Window — mossycairn85.** 2:42, MP3 128 кбит/с, зациклено с плавным появлением. Встроено как `src/assets/music/night-window.mp3`.
- **Фото столов:** `src/assets/tables/windowsill.jpg`, `stairs.jpg`, `floor.jpg`.
- **Иконки:** векторные исходники в `src-tauri/icons/src/`. `node scripts/render-icons.mjs` рендерит мастер 1024px и слои Android; `npx tauri icon src-tauri/icons/src/padik-icon-manifest.json` заново создаёт Windows `.ico`, PNG-размеры и Android-mipmap/адаптивные слои. Android-манифест также использует круглую адаптивную иконку. `public/favicon.svg` — та же картинка.
- Трек и референсы включены в проект автором; MIT покрывает исходный код и документацию, но не эти сторонние творческие ассеты.

### Поддержать проект

Необязательно — игра полностью доступна и без донатов. В приложении: **«Об игре» → «Поддержать проект»**. Те же кошельки:

- **BTC (Bitcoin):** `bc1q2ka70s4vtmrskandqj8l4d6n3kdxyxa7kf3wf7`
- **USDT (Tether USD, TRC-20):** `TUjY9p6oxKmeCQwNZwMfHqHdXuabaHpgT7`

Для первого адреса используй только **BTC**, для второго — **USDT в сети TRC-20**. Переводы из других сетей не дойдут. Спасибо! — **INV.LVL**

### Быстрый старт

**Windows**

- [Padik-1.0.1A-Windows-Setup.exe](release/Padik-1.0.1A-Windows-Setup.exe) — установщик NSIS с нашей иконкой.
- [Padik-1.0.1A-Windows-Portable.exe](release/Padik-1.0.1A-Windows-Portable.exe) — переносимый exe, установка не нужна.
- [QUICKSTART.txt](release/QUICKSTART.txt) — короткая двуязычная памятка.
- [SHA256SUMS.txt](release/SHA256SUMS.txt) — контрольные суммы релизных файлов.

**Android**

- [Padik-1.0.1A-Android-arm64.apk](release/Padik-1.0.1A-Android-arm64.apk) — arm64-v8a, minSdk 24, targetSdk 37, подписанный release APK (обычные и адаптивные иконки «Падика»).
- Собран и проверен локально через `apksigner` и `aapt2`.
- **Честно про Android:** в этом окружении нет рабочего аппаратно-ускоренного эмулятора, поэтому APK не запускался на эмуляторе или физическом устройстве. Windows-сценарии проверены в настоящем Tauri WebView; Android-упаковка, подпись и ресурсы лаунчера проверены статически. Относись к APK как к подписанной релизной сборке, не протестированной на устройстве здесь.

### Сборка из исходников

Нужны: Node.js 20+ (проверено на 24.21), npm, стабильный Rust (проверено на 1.98), Tauri CLI 2 (ставится через `npm install`), WebView2 на Windows. Собирай Windows и Android последовательно: обе команды вызывают `npm run build` и пересоздают `dist/`.

```bash
npm install
npm run app:dev        # Tauri dev
npm run check          # svelte-check
npm run build          # production-сборка Vite
cd src-tauri && cargo test --lib
cd .. && npx tauri build --bundles nsis
```

Установщик NSIS появится в `src-tauri/target/release/bundle/nsis/`; `src-tauri/target/release/app.exe` — переносимая сборка. Для Android (PowerShell; пути к SDK подставь свои):

```powershell
$env:ANDROID_HOME='C:\Users\you\AppData\Local\Android\Sdk'
$env:ANDROID_SDK_ROOT=$env:ANDROID_HOME
$env:NDK_HOME="$env:ANDROID_HOME\ndk\30.0.16248370"
$env:JAVA_HOME='C:\Program Files\Android\Android Studio\jbr'
$env:PATH="$env:JAVA_HOME\bin;$env:ANDROID_HOME\platform-tools;$env:ANDROID_HOME\cmdline-tools\bin;$env:PATH"
npx tauri android build --apk --ci --target aarch64
```

APK получится в `src-tauri/gen/android/app/build/outputs/apk/universal/release/app-universal-release.apk`. Keystore для подписи сознательно **не коммитится**; для форка создай свой keystore и `src-tauri/gen/android/keystore/keystore.properties` (или собери debug).

### Тесты

- **Rust:** `35 passed; 0 failed` при `cargo test --lib`. Покрыты сравнение карт, атака/отбой/перевод/взятие в Дураке, регрессия лимита коня (рука защитника на начало, а не остаток после отбоя), выход из игры, пагон, реванш, оценка рук покера, сайд-поты, завершение турнира, валидация лобби, приватность снапшотов, партии ботов, легальное подкидывание ботов и двуязычный пул реплик.
- **Фронтенд:** `svelte-check` — **0 ошибок** (есть несущественные предупреждения об устаревших директивах и доступности).
- **Smoke E2E:** [`scripts/e2e-v1a.mjs`](scripts/e2e-v1a.mjs) — **26/26** проверок на Tauri dev через CDP: подключение/цикл/переключатель/затухание музыки, «Статистика» с 12 ачивками, «Об игре» с INV.LVL, точные адреса BTC/USDT и отклик копирования, масштабы, переключение EN/RU, настройки с пятью столами, запуск «Паука» на общем подъездном фото-столе с 10 столбцами / 54 картами на столе / 50 в колоде, сдача и отмена сдачи, фото-стол, увеличенные карты в руке, отсутствие старых кнопок хода, мгновенный отклик карты, границы мобильного экрана и кликабельность настроек/выхода при `--safe-top` 28 px. Запуск: стартуй приложение с `WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS='--remote-debugging-port=9222 --remote-allow-origins=*'` и выполни `node scripts/e2e-v1a.mjs`.
- **Живой прогон:** атака кликом и перетаскиванием, отбой перетаскиванием, автоматическое покрытие одиночным кликом, подкидывание, «Бито»/«Забрать», полная победа в Дураке с начислением дворовых рублей и открытием ачивок, экран результата с пагоном (через временный тестовый снапшот), партия с несколькими ботами и десятью разными репликами, исправление скролла лобби на мобильном экране высотой 640 px (добавлены все три бота), «Паук» с закрытыми картами, легальным кликом-переносом и отменой, телефонный safe-area-тест. Также проверено, что восемь случайных открытий «Паука» прошли по кругу windowsill / stairs / floor (все три фото, зелёное сукно ни разу), а зелёное сукно появляется только после ручного выбора в настройках (для Дурака, покера и «Паука»). Движок пасьянса дополнительно проверен в Node: 104 уникальные карты для каждой сложности, по 8 карт каждого достоинства, раздача 54/50, закрытая колода, легальные/нелегальные ходы и удаление последовательности K→A с победой на восьми. Старые скрипты до 1.0.1A — в `scripts/legacy/`.
- **Скриншоты:** [`scripts/capture-v1a.mjs`](scripts/capture-v1a.mjs) заново снимает оба набора — английский и русский.

### Структура проекта

```text
src/
  App.svelte                  роутинг, модалки, баннер переподключения
  app.css                     токены дизайна, модалки, zoom интерфейса
  assets/
    scene.jpg                 фон стартового меню
    music/night-window.mp3    музыка меню
    tables/{windowsill,stairs,floor}.jpg
  lib/
    state.svelte.ts           состояние, настройки, язык, столы, сеть
    profile.svelte.ts         кошелёк, статистика, начисление ачивок
    achievements.ts           12 ачивок, условия, награды
    solitaire.ts              правила «Паука» (раздача, ходы, последовательности, колода, снапшоты для отмены)
    i18n.ts                   определение языка, переводы ошибок
    tables.ts, sound.ts, format.ts, types.ts
    components/
      MenuScreen.svelte       стартовое меню, позывной, входы в «Статистику» и «Об игре»
      ProfileModal.svelte     кошелёк, статистика, карточки ачивок
      AchievementIcon.svelte  12 нарисованных векторных значков
      SettingsModal.svelte, AboutModal.svelte, MusicPlayer.svelte
      GamePicker.svelte, LobbyScreen.svelte
      DurakTable.svelte       Дурак с живым броском, пагоном и наградами
      PokerTable.svelte       холдем на фото-столе, награды
      SolitaireScreen.svelte  «Паук» на общих фото-столах, справка и победа
      PlayingCard.svelte      четырёхцветные карты, масштабируемая рука
      GameTopBar.svelte, RulesModal.svelte, ToastHost.svelte, ...
src-tauri/
  src/game_core/durak.rs      движок Дурака (пагон, лимит коня, ранг последней карты)
  src/game_core/poker.rs      движок холдема (двуязычные результаты раздач)
  src/game_core/banter.json   парные RU/EN пулы реплик (включая пагон)
  src/game_core/session.rs    сессия, ходы ботов, болтливый планировщик реплик
  src/game_core/bot_ai.rs, poker_ai.rs
  src/net/                    WebSocket-протокол и LAN-хост
  src/lib.rs                  Tauri-команды
  icons/src/                  векторный мастер, слои Android, манифест
  gen/android/                проект Android (keystore исключён)
scripts/                      capture/e2e/render-icons для 1.0.1A + legacy
docs/screenshots/v1a/en|ru/   английский и русский наборы скриншотов
release/                      Windows/Android бинарники, памятка, контрольные суммы
```

### Технические заметки

- **Стек:** Tauri 2.13, Rust, Svelte 5 (руны), TypeScript, Vite 6.
- **Сеть:** хост поднимает авторитетный WebSocket-стол в локальной сети. Wi‑Fi или точка доступа телефона; **Bluetooth сознательно не используется**. Снапшоты персональные: чужие закрытые карты не утекают. Переподключившийся клиент сохраняет место и руку.
- **Масштабы и читаемость:** корневой UI использует CSS `zoom`, а карты вычисляют свой размер из `--card-ratio = cardScale / uiScale`. На телефоне рука измеряет ширину и увеличивает перекрытие карт вместо их уменьшения. Четырёхцветная колода и увеличенные углы/пипсы решают распознавание масти. Модалки позиционируются относительно масштабируемого контейнера и остаются в экране при 80–140%. **Случайный стол** выбирает только из `RANDOM_TABLE_NAMES` (три фото); зелёное сукно лежит в `TABLE_IMAGES.green` и доступно лишь ручным выбором.
- **Пагон и ачивки** — часть слоя снапшотов/профиля на Rust и TypeScript; пул фраз — локальный JSON. Реплики и результаты раздач приходят на двух языках.
- **Шрифты** (Oswald, Manrope, Russo One) встроены через Fontsource — интерфейс не требует сети.

### Лицензия

Исходный код и документация — [MIT License](LICENSE). Встроенные сторонние референсы, трек «Night Window» mossycairn85 и сторонние шрифты остаются ассетами их авторов и не перелицензируются по MIT.
