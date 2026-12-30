# How to play Precinct Redux

**English** · [Deutsch](HOWTO.de.md) · [Back to the README](../README.md)

From the download to your first mission. You need Windows and your own copy of *Future Cop: L.A.P.D.* (1998);
Precinct Redux contains no game files.

1. [Download and start](#1-download-and-start)
2. [Import your game](#2-import-your-game)
3. [Settings and controls](#3-settings-and-controls)
4. [Start a mission](#4-start-a-mission)
5. [In the mission](#5-in-the-mission)
6. [Pause menu and cheats](#6-pause-menu-and-cheats)
7. [Save and load](#7-save-and-load)
8. [If something does not work](#8-if-something-does-not-work)

## 1. Download and start

1. Download the ZIP from the [latest release](https://github.com/xen-uistudio/PrecinctRedux/releases/latest).
2. Extract it to a folder of your choice.
3. Start `PrecinctRedux.exe`.

The EXE is not signed, so Windows may show a warning the first time. Nothing needs to be installed. The launcher uses
WebView2, which is part of Windows 11.

## 2. Import your game

![The launcher before the import](images/en/launcher-import.jpg)

You can switch between German and English at the top right. Then choose one of these ways:

- **Choose file**: a CD image (`iso`, `bin`, `cue`, `img`) or a ZIP
- **Choose folder**: a folder with the game, for example on your CD
- **Drag and drop**: drop the file or folder onto the window

The launcher copies the files it needs. Your original is not changed. The US and German versions have been tested; the
French one is recognised but untested.

![The launcher is ready](images/en/launcher-ready.jpg)

When it says "Ready for duty", click **Play**. If you import several versions, choose one under "Game version". Each has
its own saved games.

## 3. Settings and controls

![Settings in the launcher](images/en/launcher-settings.jpg)

The defaults are a good start. These are worth a look:

| Setting | What it does |
|---|---|
| Mouse sensitivity | how fast you turn |
| Mission brightness | turn it up if missions are too dark for you |
| Picture format | 16:9, 16:10 or 4:3; widescreen shows more of the world |
| Modern HUD, modern start menu | switch off to get the original look |
| Double resolution | smoother edges; switch it off if the game runs slowly |

![Key bindings in the launcher](images/en/launcher-controls.jpg)

Every action can have two keys or mouse buttons. Click a field and press the new key; a right-click clears it. "Default
keys" restores everything.

| Key | Action |
|---|---|
| Mouse left / right | turn |
| W / S | forward, backward |
| A / D | strafe |
| Left mouse button or Space | light weapon |
| Right mouse button or Alt | heavy weapon |
| Middle mouse button or Ctrl | special weapon |
| Q | switch target |
| Z | jump |
| E | action |
| C | transform |
| M | map |
| Tab | camera |
| Mouse wheel | zoom out |
| Esc | pause |

## 4. Start a mission

You can skip the opening videos with Space. Then the start menu appears:

![The start menu](images/en/menu.jpg)

1. **Mode:** "Crime War" is the campaign with eight missions. In "Precinct Assault" you fight Sky Captain or a second
   player.
2. **Loadout:** choose your light, heavy and special weapon with the arrows. The bars show fire rate and damage.
3. **Difficulty:** Easy, Normal or Expert.
4. **Briefing** tells you what to do, **START** takes you there.

With "2 players" both choose their own weapons and difficulty:

![Two players](images/en/two-players.jpg)

Your key bindings apply to player 1. Network games do not work yet.

## 5. In the mission

![In the mission](images/en/mission.jpg)

- **Top left:** the radar. The white arrow in the middle is you, red dots are enemies.
- **Bottom left:** your health, below it the ammunition of your three weapons.
- **Bottom right:** short messages during the mission.

**C** transforms the robot into a vehicle and back:

![Transforming](images/transform.jpg)

**M** opens the map. The white arrow is you, red marks are enemies:

![The map](images/map.jpg)

## 6. Pause menu and cheats

![The pause menu](images/en/pause.jpg)

**Esc** pauses the mission. Controls and settings can be changed here too, and take effect at once. "Abort mission" takes
you back to the start menu.

![Cheats](images/en/cheats.jpg)

Under "Cheats" you can switch on invincibility and unlimited ammunition and change your weapons during the mission. Cheats
stay active until you quit the game.

## 7. Save and load

You save in the start menu, not during a mission: choose **Save game**, pick one of the 20 slots, type a name and confirm.
**Load game** brings it back; a double-click loads right away.

## 8. If something does not work

- **The import finds no game:** the source must contain `FCopLAPD.exe` and `febmp.bin`.
- **The mission does not start and the loading screen stays:** make sure only one copy of the game is running, close
  the window and start again.
- **The game runs slowly:** switch off "Double resolution" or make the window smaller.
- **Anything else:** open an [issue](https://github.com/xen-uistudio/PrecinctRedux/issues) and attach
  `precinctredux.log`. It is in the game folder shown in the launcher under "Game version". Please never attach game files.

---

*Future Cop: L.A.P.D.*, including its name, trademarks and the graphics visible in these screenshots, belongs to Electronic
Arts Inc. or the respective owners. The screenshots only show how to use Precinct Redux and are not covered by its licence. This is an unofficial
fan project, see the [disclaimer](../README.md#disclaimer-and-rights-to-the-original-game).
