
# Game Flow and Input: Investigation Guide

This document helps with code reviews, troubleshooting, and incremental C-to-Rust ports involving gameplay flow or input. It is a source map and tracing procedure, not an independent specification: inspect the cited code before relying on a behavior claim.

## Why this area needs end-to-end tracing

Gameplay flow is distributed across event responders, deferred actions, state-specific tickers, and shared global state. A function that requests a transition may only set an action; another part of the tick loop performs the transition later. Similarly, an input may be consumed by an earlier responder and never reach gameplay handling.

When investigating a behavior, trace:

1. Where the event enters the application and which responders receive it, in order.
2. Which responder consumes it, and the conditions under which it returns early.
3. Any flags, commands, or deferred actions it sets.
4. Where the game loop processes those values and changes persistent state.
5. Which state-specific ticker/drawer runs afterward.
6. Callers, shared state, and available tests before proposing a Rust port.

## Source map and architecture boundary

- Rust application entry and C startup call: `src/app/app.rs`, `src/game/d_game.rs`.
- C build configuration: build.rs. It compiles C files from dmc/src, dmc/src/doom, dmc/opl, dmc/pcsound, and dmc/textscreen, then links the resulting static library with Rust.
- Legacy game loop and event dispatch: `dmc/src/doom/d_main.c`.
- Core state and deferred-action declarations: `dmc/src/doom/doomdef.h`.
- Gameplay actions, command building, event responder, and ticker: `dmc/src/doom/g_game.c`.
- Menu and menu responder: `dmc/src/doom/m_menu.c`.
- Automap responder: `dmc/src/doom/am_map.c`.
- HUD/chat responder: `dmc/src/doom/hu_stuff.c`.
- Status-bar responder and many cheat sequences: `dmc/src/doom/st_stuff.c`.
- Intermission progression: `dmc/src/doom/wi_stuff.c`.
- Finale input, ticker, and finale stages: `dmc/src/doom/f_finale.c`.
- Default keyboard bindings: `dmc/src/m_controls.c`; bindings may be changed through configuration.

Rust currently calls the C `D_DoomMain` entry point through FFI. Therefore, finding Rust wrappers or an `extern "C"` function does not by itself establish which implementation is linked or used. Check the build inputs, declarations, symbol definitions, and actual link/build behavior when investigating an FFI boundary.

## Core game states and separate state machines

The `gamestate_t` enum in `dmc/src/doom/doomdef.h` contains four core states:

| State | Role |
|---|---|
| `GS_LEVEL` | Active level; gameplay, HUD/status bar, and optional automap. |
| `GS_INTERMISSION` | Completion tally and next-map presentation. |
| `GS_FINALE` | Finale text, art, or cast sequence. |
| `GS_DEMOSCREEN` | Title/help/credit pages in the attract sequence. |

Do not conflate these with:

- **Deferred `gameaction_t` values** (`ga_*`): requests processed by `G_Ticker`; they are not core states.
- **Menu state** (`menuactive`, current menu, prompt state): an overlay and its own navigation flow.
- **Automap state** (`automapactive` and related map controls): a mode within level play.
- **Pause state** (`paused` and pause command): a flag affecting simulation/sound, not a `gamestate_t`.
- **Intermission substate**: tally/map-show phases managed inside `wi_stuff.c`.
- **Finale substate**: text/art/cast phases managed inside `f_finale.c`.
- **Player state** (`PST_*`): per-player lifecycle, separate from the overall game state.

### Main transition path

```mermaid
stateDiagram-v2
    [*] --> GS_DEMOSCREEN: startup without autostart
    [*] --> GS_LEVEL: startup with autostart or netgame

    GS_DEMOSCREEN --> GS_LEVEL: new game selected and initialized
    GS_DEMOSCREEN --> GS_DEMOSCREEN: page/demo sequence advances

    GS_LEVEL --> GS_LEVEL: load/reload map
    GS_LEVEL --> GS_INTERMISSION: completion action processed

    GS_INTERMISSION --> GS_LEVEL: world-done action loads next map
    GS_INTERMISSION --> GS_FINALE: victory action starts finale

    GS_FINALE --> GS_DEMOSCREEN: title/attract flow resumes
```

The diagram omits game-mode-specific progression and menu overlays. Verify any particular edge in its source path before relying on it.

### Transition trace

- **Startup:** `D_DoomMain` calls `G_InitNew` for autostart/netgame or `D_StartTitle` otherwise (`dmc/src/doom/d_main.c`, near the end of `D_DoomMain`).
- **Attract sequence:** `D_StartTitle` schedules advancement; `D_DoAdvanceDemo` chooses a page or demo; `D_PageTicker` advances page timing (`dmc/src/doom/d_main.c`).
- **New game:** menu selection calls `G_DeferedInitNew`, which stores parameters and sets `ga_newgame`. `G_Ticker` processes the action; `G_DoNewGame`/`G_InitNew` lead to `G_DoLoadLevel`, which sets `GS_LEVEL` (`dmc/src/doom/m_menu.c`, `g_game.c`).
- **Level completion:** callers such as exit-line, boss-death, or timed-level logic may call `G_ExitLevel`, which sets `ga_completed`. `G_Ticker` invokes `G_DoCompleted`, which collects completion data and sets `GS_INTERMISSION` (`dmc/src/doom/p_spec.c`, `p_enemy.c`, `g_game.c`).
- **Intermission progression:** `WI_Ticker` advances intermission’s own phases; completion eventually calls `G_WorldDone`. That sets `ga_worlddone`, except the victory condition can set `ga_victory`. `G_Ticker` processes these actions: world-done loads the next map; victory calls `F_StartFinale` (`dmc/src/doom/wi_stuff.c`, `g_game.c`, `f_finale.c`).
- **End Game/Quit:** menu callbacks implement these actions (`dmc/src/doom/m_menu.c`). Trace the callback and confirmation response; opening or closing the menu alone does not change `gamestate`.

## Input event path

`D_ProcessEvents` in `dmc/src/doom/d_main.c` processes the event queue in this order:

1. `M_Responder(ev)`. If it returns true, the event is consumed and processing continues with the next event.
2. `G_Responder(ev)`, only if the menu responder did not consume the event.

Within `G_Responder`, behavior depends on state and responder results. In `GS_LEVEL`, it tries the HUD/chat responder, status-bar responder, and automap responder before general gameplay key handling. In `GS_FINALE`, it passes input to `F_Responder`. Follow each return value: a responder returning true consumes the event; false allows later handlers to see it.

For any key-action report or port, record at least:

| Field | Question |
|---|---|
| Event | Is this a key-down, key-up, text/character input, or another event? |
| Context | Which `gamestate` and overlay/substate are active? |
| Binding | What is the configured variable, and what is its current/default value? |
| Routing | Which responders run first? Which one consumes the event? |
| Effect | Does it change state immediately, queue an action, set a flag, or build a tic command? |
| Follow-through | Where is the queued action/flag processed? What state changes afterward? |

Do not equate a key binding with a guaranteed action: the same key can be intercepted by a menu, chat, automap, status bar, or finale handler. In responder chains, check whether each handler returns true (consumed) or false (continue).

## Input behavior entry points

Use these as starting points, not as a complete key catalog:

- **Menu navigation, menu shortcuts, and prompt callbacks:** `M_Responder` and menu callback functions in `dmc/src/doom/m_menu.c`. Defaults are in `dmc/src/m_controls.c`.
- **Demo-screen/playback input:** `G_Responder` in `dmc/src/doom/g_game.c`, including its demo/title menu activation path.
- **Gameplay input:** `G_Responder` records keys and special events; `G_BuildTiccmd` converts held keys into movement/buttons. Inspect both to understand whether an input is an immediate action or a command applied on a later game tic.
- **Pause:** key handling sets `sendpause`; command generation and `G_Ticker` later process the pause command. Follow both sides rather than treating the key event as an immediate state transition.
- **Automap:** `AM_Responder` in `dmc/src/doom/am_map.c`; map bindings are in `dmc/src/m_controls.c`. Check whether the map is active, following the player, or in overlay mode before assuming a pan/zoom key is consumed.
- **Chat and HUD:** `HU_Responder` in `dmc/src/doom/hu_stuff.c`; check `chat_on` and network/player conditions.
- **Cheats:** many cheat sequences are recognized in `ST_Responder` in `dmc/src/doom/st_stuff.c`. They consume character input and can mutate player state, so a key table that only covers menu/game responders is incomplete.
- **Finale cast:** `F_Responder` delegates to `F_CastResponder` only during the cast stage (`dmc/src/doom/f_finale.c`). Other finale stages do not necessarily respond to keys in the same way.
- **Menus and controller/mouse navigation:** `M_Responder` can translate joystick and mouse input into menu actions; keyboard-only analysis will not cover all menu transitions.

## Porting and verification guidance

- Keep **event recognition**, **action scheduling**, and **action execution** distinct when porting. A C handler that sets `gameaction` is not equivalent to the function that later executes that action.
- Identify shared globals read/written by the function, including state variables, player state, menu flags, and demo/network flags. Decide explicitly how the Rust port will represent and access them.
- At an FFI boundary, verify argument layout, integer widths, ownership/lifetime, nullability, symbol definition, and which implementation the linker selects. Do not infer ABI compatibility from a successful run alone.
- Preserve responder ordering and “consumed” behavior. A change in return value can cause the same event to trigger another handler.
- Prefer focused tests for state transitions and key routing. Where global state makes unit testing difficult, isolate a small pure decision function or define an explicit integration validation step.
- Run the narrowest useful test/build first, then broader validation. The README documents the project’s Cargo build/run steps and SDL/WAD prerequisites; do not assume a WAD is needed for compile-only tests.
- Record uncertain or mode-dependent behavior as such. Update this document only after checking the current implementation and its callers; source code remains authoritative.
