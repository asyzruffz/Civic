# Gameplay console

[Walking sandbox](Walking-sandbox.md) · [Client systems](Client-systems.md)

During gameplay, press the backquote key to open or close the console. Enter a command and press Enter. The console blocks movement and camera input while open; it does not pause simulation. Escape does not open the pause menu while the console is open. Tuning applies immediately and lasts for the current application session; it is not saved.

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

Replace the example values to tune. Each setting accepts a finite value from 0.1 to 30. Playback rate is actual resolved speed divided by the selected clip's reference speed; adjust reference speeds by watching foot contact, because the defaults are starting values and the source clips have not been calibrated for a particular ground scale. At a wall, zero velocity selects idle. Changing values does not restart an already playing clip.

Debug mode is a local cheat-style switch for development and player experimentation, not an authorization or anti-cheat mechanism. Future multiplayer and dedicated-server implementations must validate client requests and authoritative settings separately.
