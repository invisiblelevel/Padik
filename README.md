# Падик · Padik

**Дурак и техасский холдем на подъездном столе. Иногда — до утра.**  
**Durak and Texas Hold’em on a stairwell table. Sometimes till morning.**

[![Tauri 2](https://img.shields.io/badge/Tauri-2-24C8DB?logo=tauri&logoColor=white)](https://tauri.app)
[![Svelte 5](https://img.shields.io/badge/Svelte-5-FF3E00?logo=svelte&logoColor=white)](https://svelte.dev)
[![Rust](https://img.shields.io/badge/Rust-1.98-000000?logo=rust&logoColor=white)](https://www.rust-lang.org)
![Rust tests](https://img.shields.io/badge/Rust%20tests-33%20passed-2ea44f)
![Platforms](https://img.shields.io/badge/platform-Windows%20%7C%20Android-4b5563)
[![License: MIT](https://img.shields.io/badge/license-MIT-d4a24e.svg)](LICENSE)

[English](#english) · [Русский](#русский)

![Padik 1.0A start menu](docs/screenshots/v1a/menu-desktop.png)

---

## English

**Padik 1.0A** is a compact offline-first card-game app for a group of friends: the classic *podkidnoy Durak* and no-limit *Texas Hold’em*. It runs on Windows and Android, uses a local network for multiplayer, and talks, banters and swears only as much as a yard card table should. No accounts, no server, no internet connection required.

### What’s new in 1.0A

- **Live throw in Durak.** A click/tap on a hand card or dragging it up to the table attacks immediately. After the first throw, other cards of the same rank that can be tossed are softly highlighted. Click or drag them one by one.
- **Direct defence.** Drag a card from your hand onto a specific attack, or use the two-click route: tap a hand card (it lifts), then tap the attack. If a selected card beats exactly one open attack, a single click covers it right away.
- **Passing on.** In the transferable variant, drag or click a card of the same rank onto an open attack before any card is covered. Valid targets are highlighted and clearly labelled.
- **Only two contextual move buttons.** **Done** appears for the attacker once every attack is covered. **Take** appears for the defender. *Lead, Toss, Cover, Pass on* and other action buttons are gone — the cards do the work.
- **Invalid cards stay in hand.** A card that cannot be played at that moment does not fly to the table; it gives a short shake and a small haptic pulse where supported.
- **Three new yard tables.** Windowsill, Stairs and Floor replace the green felt. **Random** is the default: a new game picks one of the three and avoids repeating the previous table. A manual choice applies immediately and is saved locally. Random mode is used for the next new game as well.
- **A simpler yard UI.** Compact opponent pills with name, card count and turn indicator; short speech bubbles; a photo table in the centre; a loose fan of large hand cards; minimal settings/exit icons in the corners. No service logs, no half-screen room IDs, no casino badges or heavy panels.
- **Bot banter.** Bots now speak in short speech bubbles: attack, defence, passing on, taking, passing, trump plays, low-card warnings, and finished/fool endings for a round. Key events are more likely to produce a line; ordinary actions are rarer. Each bot has a cooldown and a per-bot ring buffer of recent lines to avoid repeats. The phrase pool lives in a local JSON file with paired Russian and English variants, and the UI shows the line in the current interface language.
- **Two independent zoom controls.** *Interface scale* (80–140%) changes text, menus, settings, buttons, opponent labels and bubbles. *Card scale* (80–150%) changes only playing cards: hand, table and deck. Both are applied live and stored locally. At large card sizes on narrow screens the hand increases the overlap between cards so the fan stays on screen instead of shrinking the cards.
- **English / Русский with automatic detection.** On first launch the language follows the system locale; if it is not Russian, English is used. You can pin English, Русский or Auto in settings. Menus, buttons, rules, statuses, results, settings, network errors and bot lines are translated.
- **Settings.** Language, table, interface scale, card scale, bot banter, menu music with its own volume, and interface sounds. Everything is saved in the browser/WebView local storage. Game progress is not saved beyond the running session.
- **Menu music.** The track **“Night Window” by mossycairn85** (2:42, 128 kbps) plays in the start menu only: it loops, fades in and out, and pauses when you go to the game picker, lobby or table. It has its own switch and volume; if the platform blocks autoplay, the first click or key press starts it. The player is bundled locally; there are no network requests for audio.
- **About the game and support.** A new **About** item in the start menu (also the top-right info icon) opens a short description of Padik, the developer’s card — **INV.LVL** — and buttons for the rules and for supporting the project. The support modal shows two donation wallets, **BTC** and **USDT TRC‑20**, with one-click copying, a “copied” confirmation and a warning to use only the correct network.
- **A new custom icon set.** Fanned ace of spades and ace of hearts on stairwell green: the `.ico` used by the Windows executable, installer and shortcuts, the Android legacy and adaptive icons, and the browser favicon all come from the same vector artwork. No default Tauri icon remains.
- **Poker gets the same yard treatment.** The same three photo tables, a compact opponent strip with chat bubbles, a big free hand, minimal controls. The full no-limit Hold’em engine is unchanged; hand results are shown in both languages. Green felt and casino frames are gone from poker too.
- **Bilingual documentation** and freshly captured screenshots in [`docs/screenshots/v1a`](docs/screenshots/v1a).

### Screens

| Start menu | In-game settings |
| --- | --- |
| ![Start menu](docs/screenshots/v1a/menu-desktop.png) | ![Settings](docs/screenshots/v1a/settings-desktop.png) |

| Durak, live hand and photo table | Durak with a bot line | Poker, simplified yard UI |
| --- | --- | --- |
| ![Durak](docs/screenshots/v1a/durak-desktop.png) | ![Banter](docs/screenshots/v1a/durak-banter.png) | ![Poker](docs/screenshots/v1a/poker-desktop.png) |

| Mobile Durak | Mobile poker | Mobile settings |
| --- | --- | --- |
| ![Mobile Durak](docs/screenshots/v1a/durak-mobile.png) | ![Mobile poker](docs/screenshots/v1a/poker-mobile.png) | ![Mobile settings](docs/screenshots/v1a/settings-mobile.png) |

| Game picker | Lobby | Rules |
| --- | --- | --- |
| ![Picker](docs/screenshots/v1a/picker-desktop.png) | ![Lobby](docs/screenshots/v1a/lobby-desktop.png) | ![Rules](docs/screenshots/v1a/rules-durak.png) |

| About the game | Support the project | Mobile support |
| --- | --- | --- |
| ![About](docs/screenshots/v1a/about-desktop.png) | ![Support](docs/screenshots/v1a/support-desktop.png) | ![Mobile support](docs/screenshots/v1a/support-mobile.png) |

![Padik icon set](docs/screenshots/v1a/icon-preview.png)

### Games and rules

- **Podkidnoy Durak.** 24, 36 or 52 cards; 2–6 players; trumps; optional passing on. The first attacker is the player with the lowest trump, or the lowest card if there are no trumps. Attack, defence, passing on, taking and a new deal are all handled by the authoritative game engine.
- **No-limit Texas Hold’em.** 2–6 players; starting stack 1,000; blinds 10/20 rising every 8 hands; dealer rotation; pre-flop, flop, turn, river; side pots; showdown evaluation for all standard five-card categories; elimination and tournament standings.
- **Luck.** 0–15%, default 7%. In Durak a player can catch a Joker that beats any card. In Hold’em luck may replace the weakest hole card, but only with a better card and never by breaking a made pair. Luck runs for people and bots alike.
- **Bots.** Three named characters (Vasyan, Seryoga, Master) with different risk styles; an optional adaptive mode changes their risk appetite. In poker the bots use Monte-Carlo equity estimates. Bot lines are generated on the host and sent in both languages.

### Controls in Durak

| I want to… | What to do |
| --- | --- |
| Attack / lead | Click or tap a hand card. It leaves for an attack immediately. On the table you may also drag the card up onto the table. |
| Toss another card | When every attack is covered and it is your turn again, softly highlighted cards of the right rank are thrown with a single click. **Done** closes the round. |
| Cover an attack | Drag a hand card onto a specific attack. Or click a hand card (it rises and valid attacks glow) and then click the attack. If a card beats exactly one open attack, a single click covers it without a second click. |
| Pass the attack on | Before any card is covered, drag a same-rank card onto any open attack or click it and use the highlighted target. Passing is available only in transferable Durak. |
| Take the table | Press **Take**. The button appears only for the defender while the round is not fully covered. |
| Finish the round | Press **Done**. It appears only for the attacking player once every attack is covered. |

Only **Done** and **Take** exist as move buttons. If a card cannot be played, it shakes in the hand.

### Settings

| Setting | Range / options | What it changes |
| --- | --- | --- |
| Language | Auto · English · Русский | The whole interface, rules, results and bot lines |
| Table | Random · Windowsill · Stairs · Floor | The photo under both Durak and poker; applied immediately |
| Interface scale | 80–140%, step 5 | Text, menus, buttons, labels, bubbles, settings |
| Card scale | 80–150%, step 5 | Playing cards only (hand, table, deck) |
| Bot banter | on / off | Hides bot speech bubbles and frees the screen |
| Menu music | on / off + volume 0–100% | “Night Window” in the start menu |
| Interface sounds | on / off | Clicks, card throws, chips, luck |

The chosen table, zoom, language, banter and music preferences are stored locally in `padik.settings.v1` (localStorage); the nickname is in `padik.playerName`, the previous table in `padik.lastTable`. Nothing here is uploaded.

### Music and assets

- **Night Window — mossycairn85.** 2:42, 128 kbps MP3, looped with a smooth fade in/out. Music is active only on the start screen. It is bundled into the app as `src/assets/music/night-window.mp3`.
- **Three table photos** are bundled as JPEGs in `src/assets/tables/` (`windowsill.jpg`, `stairs.jpg`, `floor.jpg`) and used for both games.
- The track and reference images are included in the project by the author of the build; the MIT licence below covers the source code and documentation, not those third-party creative assets.

### Support the project

The game is free and fully playable without donating. If you want to chip in, the in-app path is **About → Support the project**; the same two wallets are listed here:

- **BTC (Bitcoin):** `bc1q2ka70s4vtmrskandqj8l4d6n3kdxyxa7kf3wf7`
- **USDT (Tether USD, TRC-20):** `TUjY9p6oxKmeCQwNZwMfHqHdXuabaHpgT7`

Use only **BTC** for the first address and **USDT on the TRC-20 network** for the second. Transfers from other networks will not arrive. Thank you! — **INV.LVL**

### Quick start / Быстрый старт

**Windows**

- [Padik-1.0A-Windows-Setup.exe](release/Padik-1.0A-Windows-Setup.exe) — NSIS installer.
- [Padik-1.0A-Windows-Portable.exe](release/Padik-1.0A-Windows-Portable.exe) — portable executable, no installation required.
- [QUICKSTART.txt](release/QUICKSTART.txt) — a short bilingual getting-started note.
- [SHA256SUMS.txt](release/SHA256SUMS.txt) — checksums for all release files.

**Android**

- [Padik-1.0A-Android-arm64.apk](release/Padik-1.0A-Android-arm64.apk) — arm64-v8a, minSdk 24, targetSdk 37, signed release APK.
- The APK is built and checked locally with `apksigner` and `aapt2`.
- **Android runtime note (honest):** the Android build was not launched on an emulator or physical device in this environment. The available emulator requires hardware virtualisation, which was not available. Windows desktop flows were tested with a real Tauri WebView; Android-specific wrapping and the asset package were verified statically. Treat the Android APK as a release build that is signed and packaged, but not device-tested here.

### Build from source

Requirements: Node.js 20+ (tested with 24.21), npm, Rust stable (tested with 1.98), Tauri CLI 2 (installed by `npm install`), WebView2 on Windows.

```bash
npm install
npm run app:dev        # Tauri dev application
npm run check          # svelte-check
npm run build          # Vite production bundle
cd src-tauri && cargo test --lib
cd .. && npx tauri build --bundles nsis
```

The NSIS installer appears under `src-tauri/target/release/bundle/nsis/`. The executable at `src-tauri/target/release/app.exe` is the portable build; the project copies it to `release/` under the friendly 1.0A name. Build Windows and Android sequentially: each invokes `npm run build` and recreates `dist/`.

**Icons.** Vector sources live in `src-tauri/icons/src/` (`padik-icon.svg`, Android foreground/background). `node scripts/render-icons.mjs` renders the 1024px master and the Android layers; `npx tauri icon src-tauri/icons/src/padik-icon-manifest.json` regenerates the Windows `.ico`, PNG sizes, iOS set and the Android mipmaps in the Android project. The manifest gives Android a staircase-green adaptive background and separate lighter foreground, and `ic_launcher_round.xml` mirrors the adaptive icon for round launchers. `public/favicon.svg` is the same vector artwork.

**Android build** (PowerShell; adjust SDK paths to your machine):

```powershell
$env:ANDROID_HOME='C:\Users\you\AppData\Local\Android\Sdk'
$env:ANDROID_SDK_ROOT=$env:ANDROID_HOME
$env:NDK_HOME="$env:ANDROID_HOME\ndk\30.0.16248370"
$env:JAVA_HOME='C:\Program Files\Android\Android Studio\jbr'
$env:PATH="$env:JAVA_HOME\bin;$env:ANDROID_HOME\platform-tools;$env:ANDROID_HOME\cmdline-tools\bin;$env:PATH"
npx tauri android build --apk --ci --target aarch64
```

The release APK is produced at `src-tauri/gen/android/app/build/outputs/apk/universal/release/app-universal-release.apk`. Release signing uses a local keystore that is **not committed** to the repository; create your own keystore and `src-tauri/gen/android/keystore/keystore.properties` (or build debug) for a fork. The Android project uses cleartext LAN sockets for the local WebSocket table.

### Tests

- **Rust:** `33 passed; 0 failed` with `cargo test --lib`. The suite covers card comparisons, Durak attacks/defence/transfer/take, game end and rematch, poker hand evaluation, side pots, tournament finishing, lobby validation, snapshots/permissions and the bot banter pool.
- **Frontend:** `svelte-check found 0 errors` (56 non-blocking deprecation/a11y warnings; the project still uses Svelte’s deprecated `class:` directive in a few legacy places).
- **Smoke E2E:** [`scripts/e2e-v1a.mjs`](scripts/e2e-v1a.mjs) — 19/19 checks against the running Tauri dev app over CDP: About with INV.LVL, exact BTC/USDT wallet addresses and copy feedback, music attach/play/loop, music switch fade/pause, independent zoom, English/Russian switch, photo table, absence of legacy action buttons, immediate card response, in-game settings and mobile bounds. Start the app with `WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS='--remote-debugging-port=9222 --remote-allow-origins=*'` and run `node scripts/e2e-v1a.mjs`.
- **Screenshots:** [`scripts/capture-v1a.mjs`](scripts/capture-v1a.mjs) regenerates the final screenshot set.
- A separate manual live-game pass exercised click attack, drag attack, drag defence, automatic single-click cover, tossing a highlighted card, **Done** and **Take**; poker raise sheet, check/call, several hands with bilingual hand results and hand-over bar were also played through. Older pre-1.0A scripts are kept under `scripts/legacy/` for historical reference only.

### Project structure

```text
src/
  App.svelte                  screen routing, modals, reconnect banner
  app.css                     design tokens, modals, independent zoom rules
  assets/
    scene.jpg                 start-menu backdrop
    music/night-window.mp3    start-menu track (loops)
    tables/{windowsill,stairs,floor}.jpg
  lib/
    state.svelte.ts           app state, settings, language, table picker, network
    i18n.ts                   language detection, error translations
    tables.ts                 table type, images, random-without-repeat
    sound.ts                  WebAudio interface sounds
    format.ts                 card labels, sorting, pluralisation, helpers
    types.ts                  TypeScript mirror of the Rust protocol
    components/
      MenuScreen.svelte       start menu + nickname
      MusicPlayer.svelte      menu music controller (fade/loop/toggle)
      SettingsModal.svelte    language, tables, zoom, banter, music, sounds
      GamePicker.svelte       game, rules, network tabs
      LobbyScreen.svelte      seats, bots, LAN address, start
      DurakTable.svelte       live-throw Durak (click/drag, Done/Take)
      PokerTable.svelte       simplified photo-table Hold’em
      GameTopBar.svelte       corner settings/exit
      RulesModal.svelte       bilingual rules and luck reference
      PlayingCard.svelte      scale-aware card renderer
      ...
src-tauri/
  src/game_core/durak.rs      Durak engine
  src/game_core/poker.rs      Hold’em engine (with bilingual hand results)
  src/game_core/bot_ai.rs     Durak bots
  src/game_core/poker_ai.rs   poker bots (Monte-Carlo equity)
  src/game_core/session.rs    local session, bot turns, banter scheduler
  src/game_core/banter.json   paired RU/EN bot phrase pools
  src/net/                    WebSocket protocol and LAN host
  src/lib.rs                  Tauri commands
  icons/src/                  vector icon master, Android layers, manifests
src-tauri/gen/android/        Android Studio project (signing key excluded)
scripts/                      capture/e2e for 1.0A + legacy folder
docs/screenshots/v1a/         final screenshots
release/                      Windows/Android binaries, quick start, checksums
```

### Technical notes

- **Stack:** Tauri 2.13, Rust, Svelte 5 runes, TypeScript, Vite 6.
- **Networking:** the host runs an authoritative WebSocket table on the local network. It works over Wi‑Fi or a phone hotspot; **Bluetooth is deliberately not used** (no pairing needed). The host publishes its addresses and port; guests join by address. Snapshots are personal: nobody receives another player’s private hand. Reconnecting clients keep their seat and hand.
- **Luck and bots** are deterministic game logic in Rust, but the dice, card shuffles and bot lines use a normal random generator. A bot line includes both languages so each client can render the current interface language.
- **Scaling:** the root UI uses CSS `zoom`; cards compute their own scaled unit from `--card-ratio = cardScale / uiScale`. This keeps card size independent of UI size. The mobile hand measures available width and adds overlap between cards when the fan would overflow.
- **Menus and tables:** table photos live behind a dark vignette; cards carry their own shadows and each photo has a readability overlay. Overlays are positioned relative to the zoomed app container so settings/rules stay inside the viewport at 80–140%.
- **Fonts** (Oswald, Manrope, Russo One) are bundled locally via Fontsource, so the app needs no network to render its UI.

### Licence

Source code and documentation are released under the [MIT License](LICENSE). Bundled third-party reference images and the track “Night Window” by mossycairn85 remain the authors’ creative assets and are not relicensed by MIT.

---

<a id="русский"></a>

## Русский

**Падик 1.0A** — компактное приложение для карточных игр «для своих»: подкидной дурак и безлимитный техасский холдем. Работает на Windows и Android, по локальной сети играет с друзьями, а болтает и подкалывает ровно настолько, насколько положено дворовому столу. Без аккаунтов, без сервера и без обязательного интернета.

### Что нового в 1.0A

- **Живой бросок в Дураке.** Клик/тап по карте в руке или перетаскивание её вверх на стол сразу отправляет карту в атаку. После первого броска остальные подходящие для подкидывания карты того же достоинства мягко подсвечиваются — каждую можно докинуть кликом или перетаскиванием.
- **Прямой отбой.** Тащи карту из руки на конкретную атаку или используй путь в два клика: клик по карте в руке (она приподнимается), затем клик по атаке. Если выбранная карта бьёт ровно одну открытую атаку, одиночный клик по ней кроет атаку сразу.
- **Перевод.** В переводном режиме перетащи или кликни карту того же достоинства на открытую атаку до начала отбоя. Валидные цели подсвечиваются и подписаны.
- **Только две контекстные кнопки.** **«Бито»** появляется у атакующего, когда все атаки покрыты. **«Забрать»** — у защищающегося. Кнопок «Ходить», «Подкинуть», «Крыть», «Перевести» и прочих больше нет: управляют сами карты.
- **Невалидная карта остаётся в руке.** Она не улетает на стол, а коротко вздрагивает (шейк) и даёт лёгкий тактильный отклик там, где вибрация доступна.
- **Три новых подъездных стола.** Подоконник, Ступеньки и Пол вместо зелёного сукна. По умолчанию включён **случайный** выбор: новая партия получает один из трёх столов и старается не повторять предыдущий. Ручной выбор применяется сразу и сохраняется локально; в случайном режиме следующий новый кон будет уже с другим столом.
- **Простой дворовый интерфейс.** Компактные метки соперников с именем, числом карт и индикатором хода; короткие облачка реплик; фотография стола в центре; свободный веер крупных карт внизу; минимальные иконки настроек и выхода по углам. Без служебных лент, ID комнаты на пол-экрана, казиношных бейджей и тяжёлых панелей.
- **Трёп ботов.** Боты говорят короткими репликами в облачках: заход/подкидывание, отбой, перевод, взятие, пас, игра козырем, предупреждение о 1–2 оставшихся картах и финал коня (вышел / остался в дураках). Ключевые события звучат чаще обычных ходов. У каждого бота есть кулдаун и кольцевой буфер последних реплик, чтобы одна и та же фраза не выпадала подряд. Пул реплик лежит в локальном JSON с парными вариантами на русском и английском; интерфейс показывает реплику на текущем языке.
- **Два независимых масштаба.** *Масштаб интерфейса* (80–140%) меняет текст, меню, настройки, кнопки, метки и облачка. *Масштаб карт* (80–150%) меняет только игровые карты: руку, стол и колоду. Оба применяются сразу и сохраняются. На узких экранах при крупных картах веер сам увеличивает перекрытие карт, чтобы остаться в границах экрана и не уменьшать сами карты.
- **English / Русский с автоопределением.** При первом запуске язык берётся из системной локали: если она не русская — включается английский. В настройках можно закрепить English, Русский или Авто. Переведены меню, кнопки, правила, статусы, результаты, настройки, сетевые ошибки и реплики ботов.
- **Настройки.** Язык, стол, масштаб интерфейса, масштаб карт, трёп ботов, музыка меню с отдельной громкостью и звуки интерфейса. Всё хранится в локальном хранилище браузера/WebView. Прогресс партии не сохраняется после выхода из текущей сессии.
- **Музыка в стартовом меню.** Трек **«Night Window» — mossycairn85** (2:42, 128 кбит/с) играет только в главном меню: зациклен, плавно появляется и затухает, ставится на паузу при уходе в выбор игры, лобби или за стол. У музыки свой переключатель и громкость; если платформа блокирует автозапуск, она стартует с первого клика или нажатия клавиши. Плеер встроен в приложение, сетевых запросов за аудио нет.
- **Об игре и поддержка.** Новый пункт **«Об игре»** в стартовом меню (а также иконка информации справа сверху) показывает краткое описание «Падика», карточку разработчика — **INV.LVL** — и кнопки «Правила игры» и «Поддержать проект». В модалке поддержки — два кошелька для донатов, **BTC** и **USDT TRC‑20**, с копированием в один клик, подтверждением «Скопировано» и предупреждением использовать только правильную сеть.
- **Новый набор иконок.** Веер из туза пик и туза червей на подъездной зелени: `.ico` для exe, установщика и ярлыков Windows, обычные и адаптивные иконки Android, а также favicon браузера сделаны из одной векторной картинки. Стандартной иконки Tauri больше нет.
- **Покер в том же дворовом стиле.** Те же три фотографических стола, компактная строка соперников с облачками реплик, крупная свободная рука, минимум элементов управления. Полноценный движок безлимитного холдема сохранён; результаты раздачи показываются на двух языках. Зелёное сукно и казиношные рамки убраны и из покера.
- **Двуязычная документация** и свежие скриншоты в [`docs/screenshots/v1a`](docs/screenshots/v1a).

### Экраны

| Стартовое меню | Настройки в игре |
| --- | --- |
| ![Стартовое меню](docs/screenshots/v1a/menu-desktop.png) | ![Настройки](docs/screenshots/v1a/settings-desktop.png) |

| Дурак: живая рука и фото-стол | Дурак с репликой бота | Покер: упрощённый дворовый UI |
| --- | --- | --- |
| ![Дурак](docs/screenshots/v1a/durak-desktop.png) | ![Реплики](docs/screenshots/v1a/durak-banter.png) | ![Покер](docs/screenshots/v1a/poker-desktop.png) |

| Дурак на телефоне | Покер на телефоне | Настройки на телефоне |
| --- | --- | --- |
| ![Дурак на телефоне](docs/screenshots/v1a/durak-mobile.png) | ![Покер на телефоне](docs/screenshots/v1a/poker-mobile.png) | ![Настройки на телефоне](docs/screenshots/v1a/settings-mobile.png) |

| Выбор игры | Лобби | Правила |
| --- | --- | --- |
| ![Выбор игры](docs/screenshots/v1a/picker-desktop.png) | ![Лобби](docs/screenshots/v1a/lobby-desktop.png) | ![Правила](docs/screenshots/v1a/rules-durak.png) |

| Об игре | Поддержать проект | Поддержка на телефоне |
| --- | --- | --- |
| ![Об игре](docs/screenshots/v1a/about-desktop.png) | ![Поддержать проект](docs/screenshots/v1a/support-desktop.png) | ![Поддержка на телефоне](docs/screenshots/v1a/support-mobile.png) |

![Набор иконок Падика](docs/screenshots/v1a/icon-preview.png)

### Игры и правила

- **Подкидной дурак.** 24, 36 или 52 карты; 2–6 игроков; козырь; переводной режим. Первым ходит игрок с младшим козырем, а если козырей нет — с младшей карты. Атака, отбой, перевод, взятие и новая раздача считаются в авторитетном движке.
- **Безлимитный техасский холдем.** 2–6 игроков; стартовый стек 1 000; блайнды 10/20, растущие каждые 8 раздач; смена дилера; префлоп, флоп, тёрн, ривер; сайд-поты; вскрытие по всем стандартным пятикарточным комбинациям; выбывание и итоги турнира.
- **Фарт.** 0–15%, по умолчанию 7%. В Дураке игрок может поймать Джокера, который бьёт любую карту. В холдеме фарт может заменить самую слабую карманную карту, но только на более сильную и никогда не ломает готовую пару. Работает для людей и ботов одинаково.
- **Боты.** Три именных персонажа (Васян, Серёга, Мастер) с разным стилем риска; опциональный адаптивный режим меняет их склонность к риску. В покере они оценивают эквити методом Монте-Карло. Реплики генерируются на хосте и приходят сразу на двух языках.

### Управление в Дураке

| Что хочу | Что делать |
| --- | --- |
| Сходить / подкинуть первым | Кликни или тапни карту в руке — она сразу уйдёт в атаку. На столе карту также можно перетащить вверх. |
| Подкинуть ещё | Когда все атаки покрыты и снова твой ход, мягко подсвеченные карты нужного достоинства уходят в атаку одиночным кликом. **«Бито»** закрывает кон. |
| Покрыть атаку | Перетащи карту из руки на конкретную атаку. Либо кликни карту в руке (она приподнимется, валидные атаки подсветятся), затем кликни атаку. Если карта бьёт ровно одну открытую атаку, одиночный клик кроет её сразу. |
| Перевести ход | До начала отбоя перетащи карту того же достоинства на любую открытую атаку либо выбери её и нажми подсвеченную цель. Перевод доступен только в переводном режиме. |
| Забрать стол | Нажми **«Забрать»**. Кнопка видна только защищающемуся, пока стол не покрыт полностью. |
| Закрыть кон | Нажми **«Бито»**. Кнопка видна только атакующему, когда все атаки покрыты. |

Других кнопок хода нет — только **«Бито»** и **«Забрать»**. Невалидная карта остаётся в руке и коротко вздрагивает.

### Настройки

| Настройка | Диапазон / варианты | Что меняет |
| --- | --- | --- |
| Язык | Авто · English · Русский | Весь интерфейс, правила, результаты и реплики ботов |
| Стол | Случайный · Подоконник · Ступеньки · Пол | Фотографию под Дураком и покером; применяется сразу |
| Масштаб интерфейса | 80–140%, шаг 5 | Текст, меню, кнопки, метки, облачка, настройки |
| Масштаб карт | 80–150%, шаг 5 | Только игровые карты (рука, стол, колода) |
| Трёп ботов | вкл / выкл | Скрывает облачка реплик и освобождает экран |
| Музыка меню | вкл / выкл + громкость 0–100% | «Night Window» в стартовом меню |
| Звуки интерфейса | вкл / выкл | Клики, бросок карты, фишки, фарт |

Выбранный стол, масштабы, язык, трёп и музыка сохраняются локально в `padik.settings.v1` (localStorage); позывной — в `padik.playerName`, предыдущий стол — в `padik.lastTable`. Никуда не отправляются.

### Музыка и ассеты

- **Night Window — mossycairn85.** 2:42, MP3 128 кбит/с, зацикливание с плавным появлением и затуханием. Музыка звучит только на стартовом экране. Встроена в приложение как `src/assets/music/night-window.mp3`.
- **Три фотографии столов** лежат JPEG-файлами в `src/assets/tables/` (`windowsill.jpg`, `stairs.jpg`, `floor.jpg`) и используются в обеих играх.
- Трек и референсы включены в проект автором сборки; лицензия MIT ниже распространяется на исходный код и документацию, но не на эти сторонние творческие ассеты.

### Поддержать проект

Игра бесплатная, и играть можно без донатов. Если хочется скинуться, путь в приложении: **«Об игре» → «Поддержать проект»**; те же два кошелька продублированы здесь:

- **BTC (Bitcoin):** `bc1q2ka70s4vtmrskandqj8l4d6n3kdxyxa7kf3wf7`
- **USDT (Tether USD, TRC-20):** `TUjY9p6oxKmeCQwNZwMfHqHdXuabaHpgT7`

Для первого адреса используй только **BTC**, для второго — **USDT в сети TRC-20**. Переводы из других сетей не дойдут. Спасибо! — **INV.LVL**

### Быстрый старт

**Windows**

- [Padik-1.0A-Windows-Setup.exe](release/Padik-1.0A-Windows-Setup.exe) — установщик NSIS.
- [Padik-1.0A-Windows-Portable.exe](release/Padik-1.0A-Windows-Portable.exe) — переносимый exe, установка не нужна.
- [QUICKSTART.txt](release/QUICKSTART.txt) — короткая двуязычная памятка.
- [SHA256SUMS.txt](release/SHA256SUMS.txt) — контрольные суммы всех релизных файлов.

**Android**

- [Padik-1.0A-Android-arm64.apk](release/Padik-1.0A-Android-arm64.apk) — arm64-v8a, minSdk 24, targetSdk 37, подписанный release APK.
- APK собран и проверен локально через `apksigner` и `aapt2`.
- **Честное примечание про Android:** в этом окружении Android-сборка не запускалась на эмуляторе или физическом устройстве. Доступный эмулятор требует аппаратной виртуализации, которой здесь нет. Windows-сценарии проверены в настоящем Tauri WebView; Android-обвязка и упаковка ассетов проверены статически. Относись к APK как к подписанной и собранной релизной сборке, но не протестированной на устройстве здесь.

### Сборка из исходников

Нужны: Node.js 20+ (проверено на 24.21), npm, стабильный Rust (проверено на 1.98), Tauri CLI 2 (ставится через `npm install`), WebView2 на Windows.

```bash
npm install
npm run app:dev        # запуск Tauri в dev-режиме
npm run check          # svelte-check
npm run build          # production-сборка Vite
cd src-tauri && cargo test --lib
cd .. && npx tauri build --bundles nsis
```

Установщик NSIS появится в `src-tauri/target/release/bundle/nsis/`. Файл `src-tauri/target/release/app.exe` — это переносимая сборка; проект копирует её в `release/` под именем 1.0A. Собирай Windows и Android последовательно: обе команды вызывают `npm run build` и пересоздают `dist/`.

**Иконки.** Векторные исходники лежат в `src-tauri/icons/src/` (`padik-icon.svg`, фон и передний план Android). `node scripts/render-icons.mjs` рендерит мастер 1024px и слои Android; `npx tauri icon src-tauri/icons/src/padik-icon-manifest.json` заново генерирует Windows `.ico`, PNG-размеры, набор iOS и Android-mipmap в Android-проекте. Манифест задаёт для Android подъездно-зелёный адаптивный фон и отдельный облегчённый передний план; `ic_launcher_round.xml` повторяет адаптивную иконку для круглых лаунчеров. `public/favicon.svg` — та же векторная картинка.

**Сборка Android** (PowerShell; пути к SDK подставь свои):

```powershell
$env:ANDROID_HOME='C:\Users\you\AppData\Local\Android\Sdk'
$env:ANDROID_SDK_ROOT=$env:ANDROID_HOME
$env:NDK_HOME="$env:ANDROID_HOME\ndk\30.0.16248370"
$env:JAVA_HOME='C:\Program Files\Android\Android Studio\jbr'
$env:PATH="$env:JAVA_HOME\bin;$env:ANDROID_HOME\platform-tools;$env:ANDROID_HOME\cmdline-tools\bin;$env:PATH"
npx tauri android build --apk --ci --target aarch64
```

Release-APK получается в `src-tauri/gen/android/app/build/outputs/apk/universal/release/app-universal-release.apk`. Для подписи релиза используется локальный keystore, который **не коммитится** в репозиторий; для форка создай свой keystore и `src-tauri/gen/android/keystore/keystore.properties` (или собирай debug). Android-проект использует cleartext-сокеты для локального WebSocket-стола.

### Тесты

- **Rust:** `33 passed; 0 failed` при `cargo test --lib`. Покрыты сравнение карт, атака/отбой/перевод/взятие в Дураке, конец партии и реванш, оценка рук покера, сайд-поты, завершение турнира, валидация лобби, снапшоты и права, а также пул реплик ботов.
- **Фронтенд:** `svelte-check found 0 errors` (56 несущественных предупреждений об устаревшем `class:` и доступности; в нескольких старых местах всё ещё используется устаревшая директива Svelte `class:`).
- **Smoke E2E:** [`scripts/e2e-v1a.mjs`](scripts/e2e-v1a.mjs) — 19/19 проверок на запущенном Tauri dev через CDP: «Об игре» с INV.LVL, точные адреса BTC/USDT и отклик копирования, подключение/проигрывание/зацикливание музыки, плавное выключение/пауза, независимые масштабы, переключение RU/EN, фото-стол, отсутствие старых кнопок хода, мгновенный отклик карты, настройки в игре и границы мобильного экрана. Запуск: стартуй приложение с `WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS='--remote-debugging-port=9222 --remote-allow-origins=*'` и выполни `node scripts/e2e-v1a.mjs`.
- **Скриншоты:** [`scripts/capture-v1a.mjs`](scripts/capture-v1a.mjs) заново снимает финальный набор.
- Отдельный ручной прогон живой партии проверил: атака кликом, атака перетаскиванием, отбой перетаскиванием, автоматическое покрытие одиночным кликом, подкидывание подсвеченной карты, «Бито» и «Забрать»; в покере — окно рейза, чек/колл, несколько раздач с двуязычными результатами и панелью завершения раздачи. Старые скрипты до 1.0A лежат в `scripts/legacy/` только для истории.

### Структура проекта

```text
src/
  App.svelte                  роутинг экранов, модалки, баннер переподключения
  app.css                     токены дизайна, модалки, правила независимого масштаба
  assets/
    scene.jpg                 фон стартового меню
    music/night-window.mp3    трек стартового меню (зациклен)
    tables/{windowsill,stairs,floor}.jpg
  lib/
    state.svelte.ts           состояние, настройки, язык, выбор стола, сеть
    i18n.ts                   определение языка, переводы ошибок
    tables.ts                 типы столов, картинки, случайный выбор без повтора
    sound.ts                  WebAudio-звуки интерфейса
    format.ts                 подписи карт, сортировка, склонения, помощники
    types.ts                  TypeScript-зеркало Rust-протокола
    components/
      MenuScreen.svelte       стартовое меню и позывной
      MusicPlayer.svelte      музыка меню (затухание, цикл, переключатель)
      SettingsModal.svelte    язык, столы, масштабы, трёп, музыка, звуки
      GamePicker.svelte       игра, правила, сетевые вкладки
      LobbyScreen.svelte      состав, боты, LAN-адрес, старт
      DurakTable.svelte       Дурак с живым броском (клик/drag, Бито/Забрать)
      PokerTable.svelte       упрощённый холдем на фото-столе
      GameTopBar.svelte       угловые настройки/выход
      RulesModal.svelte       двуязычные правила и справка по фарту
      PlayingCard.svelte      карта с поддержкой масштаба
      ...
src-tauri/
  src/game_core/durak.rs      движок Дурака
  src/game_core/poker.rs      движок холдема (двуязычные результаты)
  src/game_core/bot_ai.rs     боты Дурака
  src/game_core/poker_ai.rs   боты покера (Монте-Карло)
  src/game_core/session.rs    локальная сессия, ходы ботов, трёп
  src/game_core/banter.json   парные RU/EN пулы реплик
  src/net/                    WebSocket-протокол и LAN-хост
  src/lib.rs                  Tauri-команды
  icons/src/                  векторный мастер, слои и манифест иконок
src-tauri/gen/android/        проект Android Studio (ключ подписи исключён)
scripts/                      capture/e2e для 1.0A + папка legacy
docs/screenshots/v1a/         финальные скриншоты
release/                      Windows/Android бинарники, памятка, контрольные суммы
```

### Технические заметки

- **Стек:** Tauri 2.13, Rust, Svelte 5 (руны), TypeScript, Vite 6.
- **Сеть:** хост поднимает авторитетный WebSocket-стол в локальной сети. Работает по Wi‑Fi или через точку доступа телефона; **Bluetooth сознательно не используется** (не нужно спаривание). Хост публикует свои адреса и порт, гости подключаются по адресу. Снапшоты персональные: чужие закрытые карты никому не приходят. Переподключившийся клиент сохраняет место и руку.
- **Фарт и боты** — детерминированная игровая логика на Rust, но броски, перемешивание и реплики используют обычный генератор случайных чисел. В реплике бота приходят оба языка, поэтому каждый клиент показывает текущий язык интерфейса.
- **Масштаб:** корневой UI масштабируется через CSS `zoom`; карты вычисляют собственный размер из `--card-ratio = cardScale / uiScale`. Поэтому размер карт не зависит от размера интерфейса. На телефоне рука измеряет доступную ширину и увеличивает перекрытие карт, если веер не помещается.
- **Меню и столы:** фотографии столов лежат под затемняющей виньеткой; карты имеют собственные тени, а у каждой фотографии есть слой для читаемости. Оверлеи позиционируются относительно масштабируемого контейнера приложения, поэтому настройки и правила остаются внутри экрана при 80–140%.
- **Шрифты** (Oswald, Manrope, Russo One) встроены локально через Fontsource — интерфейс не требует сети.

### Лицензия

Исходный код и документация распространяются по [лицензии MIT](LICENSE). Встроенные сторонние референсы и трек «Night Window» mossycairn85 остаются творческими ассетами их авторов и не перелицензируются по MIT.
