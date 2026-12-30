# Precinct Redux

**English** · [Deutsch](README.de.md)

> [!IMPORTANT]
> **Unofficial fan project.** *Future Cop: L.A.P.D.*, including its name and trademark rights, belongs to **Electronic
> Arts Inc.** Precinct Redux is not affiliated with, endorsed or supported by Electronic Arts and contains no files of the
> original game. See the [disclaimer](#disclaimer-and-rights-to-the-original-game).

An unofficial modernisation of *Future Cop: L.A.P.D.* (1998): with mouse and keyboard on Windows, written in
Rust with a Tauri launcher. Up to version 0.3.0 this project was called FutureCop.
A single EXE of about 4 MB that needs no .NET or other runtime; the launcher uses WebView2, which is
part of Windows 11.

**The idea:** modernise the game as far as possible without changing the original files on your disk and
without shipping any of them. Controls, menus, HUD and graphics are improved in memory while you
play; only saved games, settings and a log are written to disk. You need your own copy of the game.

## Thanks to future_rust_cop

This project would not exist without [future_rust_cop](https://github.com/RadiatorTwo/future_rust_cop) by
**RadiatorTwo**. The knowledge about the addresses and structure of the game comes from there, and parts
of our code are based on it (MIT, see `third_party`).

**Looking for the original experience?** If you want the original gameplay or want to play with a
controller, [future_rust_cop](https://github.com/RadiatorTwo/future_rust_cop) should be your first stop. It also
runs on Linux and macOS. Precinct Redux is for those who want a modernised version with mouse and keyboard.

## Disclaimer and rights to the original game

**Rights.** *Future Cop: L.A.P.D.* was released in 1998 by **Electronic Arts**. All rights to the original game, including
the name "Future Cop: L.A.P.D.", trademarks, logos, copyright, graphics, sound, music, videos and program code, belong to
Electronic Arts Inc. or their respective owners. This project claims no rights to any of it. The name of the original is
used only to say which game Precinct Redux works with.

**No affiliation.** Precinct Redux is an unofficial fan project. It is not affiliated with, endorsed, sponsored or supported by
Electronic Arts, nor by the Los Angeles Police Department or the City of Los Angeles. All other names and trademarks belong
to their owners.

**No game content.** Neither this repository nor the releases contain files of the original game. You need your own,
legally acquired copy. Please do not ask for game files here and do not share them.

**No warranty.** The program is provided as is, without any warranty, and you use it at your own risk. To the extent permitted
by law, the author is not liable for damage such as lost saved games. The terms of the [GPLv3](LICENSE), sections 15 to 17,
apply.

**For rights holders.** If you believe something here infringes your rights, please open an
[issue](https://github.com/xen-uistudio/PrecinctRedux/issues). We will look into it promptly.

## Hoping for a GOG release

We hope that *Future Cop: L.A.P.D.* will one day be officially re-released on [GOG](https://www.gog.com),
so that everyone can easily buy the game legally again. If that happens, we would like to support that
version here too. This is only a wish: the project has no connection to GOG, and we know of no such plans.

## Game files

The program contains no game files. The launcher imports them from your own copy: a CD image (ISO 9660
or UDF; `iso`, `bin`, `cue`, `img`), a ZIP (also with an image inside) or a folder, using the buttons or
by dropping it onto the window. The US, German and French versions are recognised; the German and US
versions have been tested.

## Download and play

![Precinct Redux in a mission](docs/images/en/mission.jpg)

**New here?** The [illustrated guide](docs/HOWTO.md) takes you from the download to your first mission.

1. Download the ZIP from the [releases](https://github.com/xen-uistudio/PrecinctRedux/releases) and extract it.
2. Start `PrecinctRedux.exe`.
3. In the launcher, import your CD image, ZIP or game folder and click "Play".

The program is available for Windows only so far. The EXE is not signed, so Windows may show a warning
the first time you start it.

Each imported version is stored in `%LOCALAPPDATA%\precinctredux.launcher\spiele\<version>` with its own
saved games. Importing again replaces only the game files. You can also play without importing: put a
folder `game_files\FCopLAPD` next to the program (videos in `game_files\Video`) or choose any folder in
the launcher.

## Controls

| Key | Action |
|---|---|
| Mouse left / right | turn |
| W / S | forward, backward |
| A / D or arrow left / right | strafe, as fast as walking forward |
| Space or left mouse button | light weapon |
| Alt or right mouse button | heavy weapon |
| Ctrl or middle mouse button | special weapon |
| Z | jump |
| X | action |
| Q | switch target |
| M | map |
| Tab | camera |
| Mouse wheel | zoom out |
| C | transform |
| Esc | pause |

Esc opens the pause menu inside the game (resume, controls, settings, cheats, abort mission). The same
settings, including the controls, are available under Settings in the start menu and in the launcher.
Key bindings are saved in `registry.txt` (`Key...`) and apply to player 1.

The picture format is 16:9, 16:10 or 4:3 ("Picture format" in the settings; at first the one closest to
your screen). In widescreen you see more of the world at the sides, nothing is stretched, and the displays
move to the edges. You can resize and maximise the window freely; it keeps the chosen format. Missions are
rendered at the resolution of the window. The launcher remembers the size in `fenster.txt`, a directly started game in
`registry.txt` (`WindowWidth`).

The launcher and our menus are available in English and German. Voices, videos and texts of the game
itself depend on the imported version.

## Build and run

You need Rust and the Visual Studio C++ build tools (x86), but neither npm nor tauri-cli.

    rustup target add i686-pc-windows-msvc
    cd src-tauri
    cargo build --release
    target\i686-pc-windows-msvc\release\PrecinctRedux.exe

Without arguments the launcher opens: import, game version, language (follows Windows at first, saved in
`sprache.txt`), settings, key bindings, play. The game runs in the same window; "Quit" in the game takes
you back to the launcher, the X closes everything.

`PrecinctRedux.exe --play` or `PrecinctRedux.exe <game folder>` starts the game directly in a window of its own,
`PrecinctRedux.exe --import <source> <target folder>` imports without a user interface. The program looks for
`game_files\FCopLAPD` next to the EXE and in all folders above it.

## How it works

The original 32-bit code of the game runs directly in a process of its own, which the EXE starts from
itself. We place the game's EXE at its fixed address 0x400000 and connect its imports: most go to
Windows, the rest to our own code.

| Folder | Contents |
| --- | --- |
| `ui` | the launcher's user interface (HTML, CSS, JavaScript without a build step); `lang.js` holds the English texts |
| `src-tauri` | the program in Rust, Tauri settings, address tables of the game versions in `data` |
| `third_party` | licences of future_rust_cop and the Rust libraries |
| `game_files` | your own game files if you work without importing; never in the repository |

In `src-tauri/src`:

| Folder or file | Purpose |
| --- | --- |
| `main.rs` | entry point: launcher or game process |
| `launcher/` | the launcher (`mod.rs`), reading images, ZIPs and folders (`archive`), selecting and storing the game files (`import`), the shared window (`host`), starting the game process and reserving its memory (`start`) |
| `runtime/` | the game process (`game`), loading the EXE and detecting its version (`image`), addresses and redirections (`mem`), imports and replacement functions (`imports`), Windows calls (`native`), `registry.txt` (`registry`), log (`log`), fixes for crashes of the original (`repair`) |
| `video/` | menus and loading screens (`ddraw`), 3dfx Glide on OpenGL 3.3 (`glide`, `gl`, `shaders`), window size and picture format (`window`), widescreen (`wide`), videos through DirectShow (`movie`), perspective-correct textures (`depth`, `walker`), in-between frames while the game logic stays at 37.5 steps per second (`smooth`) |
| `hud/` | modern HUD (`mod.rs`), radar, weapon icons (`icons`), upscaled in-mission clips (`film`) |
| `input/` | mouse turning (`mouse`), key bindings (`controls`), strafing speed (`strafe`), mouse wheel (`zoom`) |
| `menu/` | menu surface (`overlay`) and drawing with GDI+ (`canvas`), start menu, pause menu and the individual pages; saved games in `save.cfg`, in the original format |
| `cheats.rs`, `settings.rs`, `lang.rs` | cheats, settings, English texts (German is in the code) |
| `testing.rs` | screenshots and input for automated checks |

For testing: `FC_TRACE=1` (all Windows calls), `FC_SHOT=folder` (screenshots), `FC_INPUT` (input, see
`testing.rs`), `FC_CORE` (processor core), `FC_DATA` (the launcher's data folder),
`PrecinctRedux.exe --check-start`. The log is `precinctredux.log` in the game folder. Comments in the code are
in German.

## To do

1. Borderless full screen
2. Network play (DirectPlay)
3. Test the French version; our menus are only available in English and German

## Licence

Precinct Redux is available under two licences, see [LICENSING.md](LICENSING.md):

- **[GPLv3](LICENSE)** for everyone, free of charge: use it, change it, pass it on. If you pass on a version, its source
  code must be available under the GPLv3 too.
- **[Commercial licence](COMMERCIAL.md)** by agreement, for example for a closed-source release on Steam or GOG.

Neither covers the original game, whose rights belong to Electronic Arts: its files, including `FCopLAPD.exe` and
CD images, must not be added to this repository or to a release. If you pass on the compiled EXE, include `LICENSE`,
`LICENSING.md` and the `third_party` folder, which contains the licences of future_rust_cop and of the Rust libraries
used, and say where the source code is. For contributions see [CONTRIBUTING.md](CONTRIBUTING.md).
