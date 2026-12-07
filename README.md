# Geometry Rush

A native Rust desktop port of the Geometry Dash-style precision platformer.
Built with [`macroquad`](https://macroquad.rs) (0.4, audio feature), `serde`, and `serde_json`.
All audio is synthesized procedurally — no external assets required.

## Features

- 9 completable main levels (plus a custom level from the editor)
- 6 original custom soundtracks (one per stage theme): NEON DREAMS, CIRCUIT PULSE,
  INFERNO DRIVE, VOID SIGNAL, TOXIC GROOVE, CRIMSON HEART
- 7 game modes: cube, robot, ship, ball, ufo, wave, spider
- Portals, jump orbs, jump pads, spikes, saws, coins, practice checkpoints
- Practice mode with checkpoints, attempt counter, progress bar, coin collection
- Main menu, level select, settings, help, pause, level-complete screens
- Built-in level editor (test, save, clear custom levels)
- Progress saved to `%APPDATA%\GeometryRush\save.json` (fallback: local file)
- Fixed 960×540 virtual render with letterbox scaling to any window size

## Controls

| Action | Key |
|--------|-----|
| Jump / fly up | Space, Up, W, or left mouse |
| Ship hold | Hold jump key |
| Pause | P |
| Restart level | R |
| Return to menu | Escape |

In the editor: click tiles to place, right-click to erase, use the palette to switch tools,
then "Test" to play your custom level or "Save" to store it.

## Run

### Pre-built binary (Windows)

Double-click `geometry-rush.exe` in this folder, or open a terminal here and run:

```
.\geometry-rush.exe
```

### Screenshot mode (debug)

Capture specific screens to PNG:

```
.\geometry-rush.exe --shot           # gameplay screenshot
.\geometry-rush.exe --shot-menu      # main menu screenshot
.\geometry-rush.exe --screen levels  # level-select screenshot
.\geometry-rush.exe --screen settings
.\geometry-rush.exe --screen help
.\geometry-rush.exe --screen editor
.\geometry-rush.exe --screen pause
.\geometry-rush.exe --screen complete
.\geometry-rush.exe --screen dead
.\geometry-rush.exe --screen level2  # jump straight into level 2
```

### Build from source

Requirements:
- Rust toolchain (GNU/MSVC): https://rustup.rs
- MinGW GCC on PATH for Windows GNU target (the repo's `.cargo/config.toml` points at the WinLibs MinGW)

```powershell
# Set PATH so cargo finds rustc and the MinGW linker
$env:Path = "$env:USERPROFILE\.cargo\bin;C:\Users\Acer\AppData\Local\Microsoft\WinGet\Packages\BrechtSanders.WinLibs.POSIX.UCRT_Microsoft.Winget.Source_8wekyb3d8bbwe\mingw64\bin;$env:Path"

# Use an ASCII target dir because the project folder path contains non-ASCII chars
$env:CARGO_TARGET_DIR = "C:\Users\Acer\AppData\Local\Temp\geomrush-target"

cargo build --release
```

The release binary lands at `%CARGO_TARGET_DIR%\release\geometry-rush.exe`. Copy it next to this README to run standalone.

## Saves & Settings

- Save file: `%APPDATA%\GeometryRush\save.json`
  - best completion % per level, collected coins, cleared flags
- If `%APPDATA%` is unavailable, falls back to a `save.json` next to the executable.
- Settings (fullscreen, music volume, sfx volume) are stored in the same file.

## Level list

Difficulty rises with every level: more mechanics, tighter wave corridors and
higher speed portals.

| # | ID | Name | Difficulty | Theme | Track |
|---|----|------|------------|-------|-------|
| 1 | lvl1 | Starter Dash | Easy | Neon | CIRCUIT PULSE |
| 2 | lvl2 | Rocket Run | Normal | Inferno | INFERNO DRIVE |
| 3 | lvl3 | Gravity Flip | Hard | Void | VOID SIGNAL |
| 4 | lvl4 | Wave Trial | Harder | Toxic | TOXIC GROOVE |
| 5 | lvl5 | Final Chaos | Expert | Rose | CRIMSON HEART |
| 6 | lvl6 | Neon Circuit | Expert+ | Neon | CIRCUIT PULSE |
| 7 | lvl7 | Toxic Rush | Insane | Toxic | TOXIC GROOVE |
| 8 | lvl8 | Crimson Sky | Extreme | Inferno | INFERNO DRIVE |
| 9 | lvl9 | Hyperdrive | Legend | Rose | CRIMSON HEART |

(Themes cycle through Neon → Inferno → Void → Toxic → Rose.)

## Changelog / Co je nového

- **Full level redesign with a real difficulty curve**: every level was rebuilt
  around the jump arc of its speed, so spacing is always fair, and the nine
  levels ramp from a calm cube tutorial to a long mixed-mode gauntlet.
- **Geometry Dash-style wave**: the wave arrow now points along its flight path,
  leaves a smooth tapering zigzag trail, and has proper corridor sections
  (alternating top/bottom gates) that get tighter in later levels.
- **Mode hints**: entering a portal now shows a short hint (e.g.
  "WAVE - HOLD = UP / RELEASE = DOWN").
- **Level decorations** (crystals, rings, floating diamonds) are now rendered.
- **Fixed camera direction**: the world now scrolls left as the player moves right
  (previously the camera offset sign was inverted, so the scenery appeared to move
  backwards). The camera now locks the player at 30% of the screen width.
- **Restart no longer snaps the camera to 0** — it re-anchors at the spawn point.
- **Graphics polish**: smooth vignette, horizon haze, player glow aura + floor light
  pool, drifting background shapes, dust motes, shooting stars, nebula clouds, coin
  sparkles, spike/block glow, goal beam, cube gloss highlight, glowing particle trails.

## License

MIT

---

Czech / Čeština:

Toto je nativní desktopová aplikace (Windows .exe) napsaná v Rustu ve stylu Geometry Dash.
Přidáno více dokončitelných levelů (celkem 9) a šest vlastních syntetizovaných skladeb.
Levely byly znovu navrženy s postupnou obtížností (Easy → Legend) a wave módem jako v Geometry Dash
(drž = nahoru, pusť = dolů), včetně koridorů mezi překážkami.
Ovládání: mezerník/šipka nahoru/W nebo myč k skoku, P pauza, R restart, Esc menu.
Spuštění: `.\geometry-rush.exe`. Sestavení: `cargo build --release` (viz výše).