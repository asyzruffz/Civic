# Gameplay console

[Implementation guides](README.md) · [Game controls](Runtime.md#sandbox-and-controls) · [Shared scene assets](Assets.md#shared-scene-assets)

Use the console during play to inspect server settings, tune locomotion and try scene placements. Changes last until the session ends. Save permanent changes to a location in the [scene editor](Assets.md#scene-editor).

## Open the console

1. Press **Backquote** in the sandbox. The console takes keyboard focus and blocks local movement and camera input. The server clock continues to run.
2. Type `status` and press **Enter** or **Numpad Enter**. The response shows the debug switch and each setting's current value. Long responses scroll within the available window height.
3. If the response says `Debug: off`, enter `debug civic` before changing settings or editing scenes. Debug builds start with the switch on and release builds start with it off.
4. Press **Backquote** or **Escape** to close the console and return to play.

| Command | Purpose |
| --- | --- |
| `help` | List the commands and settings registered by this server. |
| `status` | Inspect debug mode and the four tuning values. |
| `debug civic` | Toggle debug mode for the session. Check the current state before toggling. |
| `reset` | Restore movement and animation defaults. Requires debug mode. |

## Movement and animation

With debug mode on, enter `set <name> <value>`. Each value must be a finite number from 0.1 through 30. All four settings use world units per second.

| Setting | Default | What it controls |
| --- | ---: | --- |
| `walk.speed` | 3.5 | How fast the character walks on clear ground. |
| `run.speed` | 6.0 | How fast the character runs on clear ground. |
| `walk.reference` | 2.0 | The speed at which the walk clip plays at its recorded rate. |
| `run.reference` | 6.0 | The speed at which the run clip plays at its recorded rate. |

The client divides actual speed after collision handling by the clip's reference speed. A character walking at 3.5 units per second with a reference of 2.0 plays the walk cycle at 1.75×. When the character comes to a stop, the client selects idle.

To check foot contact, enter `set walk.reference 3.5`, close the console and walk on level ground. At full walking speed the clip now plays at 1×. Raise the reference to slow the cycle or lower it to speed up the cycle. Playback adjusts in place. Use `reset` to return all four settings to their defaults.

## Live scene edits

A **slot** names a placement in the running world. A **key** identifies a scene in the project's catalog. A **ticket** identifies one request to change that world. Every `scene` command requires debug mode.

| Command | Effect |
| --- | --- |
| `scene add <slot> <key> <x> <y> <z> [seed]` | Queue a placement in an empty slot. |
| `scene replace <slot> <key> <x> <y> <z> [seed]` | Queue a replacement for an occupied slot. The current placement stays active until the replacement succeeds. |
| `scene remove <slot>` | Queue removal of the active placement. |
| `scene status <ticket>` | Inspect a request. Its state can be `Pending`, `Applied`, `Cancelled` or `Failed` with a reason. |
| `scene cancel <ticket>` | Ask the server to cancel a pending placement. The cancellation receives its own ticket. |

Use letters, digits, dots, hyphens or underscores for the slot. Supply finite XYZ coordinates. The optional unsigned integer seed overrides the root scene's generation seed for this instance.

### Try a bench in Merebridge

Enter `scene add event-bench models.furniture.bench -76 0 -8 123`. If the server replies `Scene edit 1 queued.`, enter `scene status 1`. Use the number in your own reply if it differs.

When the ticket reads `Applied`, look for the bench. Enter `scene remove event-bench` and check the new ticket to confirm removal. If a placement fails, check the scene key, the slot's current state and the space available around the coordinates. The server checks for overlap with existing solids and characters before activation.

## Command ownership

The [client console](../../Codes/civic_client/src/console/) sends commands as session requests and displays server replies. The [server registry](../../Codes/civic_server/src/console/) dispatches them. Movement and animation register settings, defaults and accessors. The [scene feature](../../Codes/civic_server/src/scene/console_command.rs) owns the syntax and behavior of `scene`.

Debug mode is a session switch for experimentation. The server validates values and returns both animation reference speeds to the client with the command result.
