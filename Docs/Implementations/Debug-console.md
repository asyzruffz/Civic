# Gameplay console

[Implementation guides](README.md) · [Runtime](Runtime.md)

During gameplay, use Toggle console to open or close the console. Type a command and use Submit command. The default keys are Backquote and Enter. The console sends each command to the server and displays its response. The output grows to fit the response within the window and scrolls when it exceeds the available height. It blocks movement and camera input while open; the server continues running. Pause / Back closes the console. Server tuning lasts for the current game session; it is not saved.

| Command | Effect |
| --- | --- |
| `help` | List commands. |
| `status` | Display debug mode and current tuning values. |
| `debug civic` | Toggle debug mode. Debug builds start with it on; release builds start with it off. |
| `set walk.speed 3.5` | Set walking speed in world units per second. Requires debug mode. |
| `set run.speed 6` | Set running speed in world units per second. Requires debug mode. |
| `set walk.reference 2.0` | Set the world speed at which the walk clip plays at its original rate. Requires debug mode. |
| `set run.reference 6` | Set the world speed at which the run clip plays at its original rate. Requires debug mode. |
| `reset` | Restore movement and animation values to defaults. Requires debug mode. |
| `scene add <slot> <key> <x> <y> <z> [seed]` | Queue a scene placement. Requires debug mode. |
| `scene replace <slot> <key> <x> <y> <z> [seed]` | Queue a replacement for a scene slot. Requires debug mode. |
| `scene remove <slot>` | Queue removal of a scene slot. Requires debug mode. |
| `scene cancel <ticket>` / `scene status <ticket>` | Cancel a pending scene edit or inspect its status. Requires debug mode. |

Replace the example values to tune. Each setting accepts a finite value from 0.1 to 30. Playback rate is actual resolved speed divided by the selected clip's reference speed; adjust reference speeds by watching foot contact, because the defaults are starting values and the source clips have not been calibrated for a particular ground scale. At a wall, zero velocity selects idle. Changing values does not restart an already playing clip.

Debug mode is a server-side session switch for development and player experimentation, not an authorization or anti-cheat mechanism. The server validates tuning values and returns animation reference values to the client for presentation.

The server console registry dispatches registered commands. Feature modules register their commands, settings, defaults, and resource accessors; the shared `set`, `status`, and `reset` commands use those accessors to operate on authoritative values. The scene module registers and handles `scene` commands with its plugin. The console provides dispatch and console-wide commands.
