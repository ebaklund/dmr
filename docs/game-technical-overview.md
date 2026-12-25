
# Game Technical Overview

This document summarizes how the application works, including its subsystems,
behavior, data flow, shared state, and C/Rust boundaries. It supports
investigation, maintenance, and porting. The source remains authoritative:
recheck cited code and callers before relying on a claim.

The existing coverage focuses on game flow and input. Expand the overview as
other parts of the application are investigated and verified.

## Why this area needs end-to-end tracing

Gameplay flow is distributed across event responders, deferred actions, state-specific tickers, and shared global state. A function that requests a transition may only set an action; another part of the tick loop performs the transition later. Similarly, an input may be consumed by an earlier responder and never reach gameplay handling.

For an input investigation, use the checklist under [Responder chain](#responder-chain)
to follow the event from its producer through the resulting state change.

## Source map and architecture boundary

- Rust application entry and C startup call: `src/app/app.rs`, `src/game/d_game.rs`.
- C build configuration: `build.rs` compiles C files from `dmc/src`,
  `dmc/src/doom`, `dmc/opl`, and `dmc/pcsound`. It also adds
  `dmc/textscreen` as an include directory.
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
| `GS_LEVEL` | Active level, including gameplay demo playback; HUD/status bar and optional automap. |
| `GS_INTERMISSION` | Completion tally and next-map presentation. |
| `GS_FINALE` | Finale text and artwork. |
| `GS_DEMOSCREEN` | Title/help/credit pages in the attract sequence. |

Do not conflate these with:

- **Deferred `gameaction_t` values** (`ga_*`): requests processed by `G_Ticker`; they are not core states.
- **Menu state** (`menuactive`, current menu, prompt state): an overlay and its own navigation flow.
- **Automap state** (`automapactive` and related map controls): a mode within level play.
- **Pause state** (`paused` and pause command): a flag affecting simulation/sound, not a `gamestate_t`.
- **Intermission substate**: tally/map-show phases managed inside `wi_stuff.c`.
- **Finale substate**: text and artwork stages are entered by the current
  finale logic. Cast handlers exist, but no current transition enters the cast
  stage (`dmc/src/doom/f_finale.c`).
- **Player state** (`PST_*`): per-player lifecycle, separate from the overall game state.

### Main transition path

```mermaid
stateDiagram-v2
    [*] --> GS_DEMOSCREEN: normal startup without autostart
    [*] --> GS_LEVEL: autostart, netgame, or demo playback

    GS_DEMOSCREEN --> GS_LEVEL: new game or attract demo starts
    GS_LEVEL --> GS_DEMOSCREEN: attract demo ends

    GS_LEVEL --> GS_LEVEL: load/reload map
    GS_LEVEL --> GS_INTERMISSION: completion action processed

    GS_INTERMISSION --> GS_LEVEL: world-done action loads next map
    GS_INTERMISSION --> GS_FINALE: victory action starts finale

    GS_FINALE --> GS_DEMOSCREEN: confirmed End Game may schedule title
```

The diagram omits game-mode-specific progression and menu overlays. Verify any particular edge in its source path before relying on it.

### Transition trace

- **Startup:** `D_DoomMain` calls `G_InitNew` for autostart/netgame or `D_StartTitle` otherwise (`dmc/src/doom/d_main.c`, near the end of `D_DoomMain`).
- **Attract sequence:** `D_StartTitle` schedules advancement.
  `D_DoAdvanceDemo` selects a page or schedules a demo. Demo playback enters
  `GS_LEVEL`; when an ordinary attract demo ends, advancement returns to a page
  in `GS_DEMOSCREEN`. Single-demo playback exits instead (`dmc/src/doom/d_main.c`,
  `g_game.c`).
- **New game:** menu selection calls `G_DeferedInitNew`, which stores parameters and sets `ga_newgame`. `G_Ticker` processes the action; `G_DoNewGame`/`G_InitNew` lead to `G_DoLoadLevel`, which sets `GS_LEVEL` (`dmc/src/doom/m_menu.c`, `g_game.c`).
- **Level completion:** callers such as exit-line, boss-death, or timed-level logic may call `G_ExitLevel`, which sets `ga_completed`. `G_Ticker` invokes `G_DoCompleted`, which collects completion data and sets `GS_INTERMISSION` (`dmc/src/doom/p_spec.c`, `p_enemy.c`, `g_game.c`).
- **Intermission progression:** `WI_Ticker` advances intermission phases. In
  ordinary single-player intermissions, the completed tally waits for attack or
  use input. On map 8, `WI_drawStats` sets the advancement flag when it draws
  the completed tally. If drawing is suppressed, automatic advancement can
  wait until drawing resumes or input triggers it. Progression calls
  `G_WorldDone`, which sets `ga_victory` on map 8 and `ga_worlddone` otherwise.
  `G_Ticker` processes the action: world-done loads the next map; victory calls
  `F_StartFinale` (`dmc/src/doom/wi_stuff.c`, `g_game.c`, `f_finale.c`).

- **End Game/Quit:** menu callbacks implement these actions (`dmc/src/doom/m_menu.c`). Trace the callback and confirmation response; opening or closing the menu alone does not change `gamestate`.

## Input event path

### Queue and FFI boundary

- `BuildNewTic` calls `I_StartTic` and then `D_ProcessEvents`. The identified
  keyboard, mouse, joystick, and quit producers run during `I_StartTic`;
  dispatch pops events afterward (`dmc/src/d_loop.c`, `i_video.c`,
  `i_input.c`, `i_joystick.c`, and `doom/d_main.c`).
- For key-down events, C `I_HandleKeyboardEvent` obtains `data1` from
  `TranslateKey`, `data2` from Rust's `I_LocalizedKey`, and `data3` from C
  `GetTypedChar`. It posts the event only when `data1` is nonzero. In vanilla
  mapping, `I_LocalizedKey` returns the translated key; otherwise it returns
  the layout key if it is ASCII, or NUL if it is not. Key-up uses the
  translated key and is likewise posted only when it is nonzero.
- When text input is enabled in vanilla mode, C `GetTypedChar` passes the
  translated key and SDL Shift state to Rust's `I_VanillaTypedChar`. The Rust
  mapping replaces the former C `shiftxform` table.
- `tests/keyboard_mapping.rs` tests localized-key selection, vanilla shifted
  mapping, and their C facades. It does not exercise the complete SDL-to-queue
  path or SDL modifier acquisition.
- When mouse input is enabled and the window is focused, `I_GetEvent` forwards
  wheel events to C `I_HandleMouseEvent`, which calls Rust's
  `I_PostMouseWheelEvents`. Positive vertical movement selects the up button;
  zero or negative movement selects down. Rust posts a press followed by a
  release, preserving other button bits and clearing the selected bit even if
  it was already set. C retains the resulting button state.
- `tests/mouse_wheel.rs` tests the Rust facade and queue, including both
  directions, zero movement, and an already-set wheel bit. It does not exercise
  the C SDL caller.
- For mouse-button presses and releases, C validates the SDL button number and
  translates it to a Doom button index. Rust's `I_PostMouseButtonEvent` updates
  the mask and posts a mouse event; C retains the returned mask. An index outside
  the width of the mask leaves it unchanged and posts no event.
- `tests/mouse_button.rs` exercises presses, repeated presses, releases, and
  preservation of another button through the Rust facade and queue. It also
  tests rejection of an out-of-range index by the state-update function; it does
  not exercise C's SDL validation or translation.
- `I_StartTic` polls SDL events before calling `I_ReadMouse` when mouse input
  is enabled and the window is focused. C passes the relative sample, current
  button mask, and both axes' settings to Rust's `I_PostMouseMotionEvent`.
  Rust skips a raw zero pair; otherwise it accelerates both axes, reverses Y
  with saturation, and posts one event.
- `tests/mouse_motion_event.rs` tests the Rust facade and queue, including
  distinct axis settings and nonzero input transformed to zero. It does not
  exercise SDL polling or C's axis wiring.
- `accelerate_mouse` subtracts the threshold before converting to `f32` and
  truncates the result toward zero. Its tests are in a file named
  `tests/mouse_acceleration.rs` followed by a trailing U+0020 space. Rename
  the file before relying on normal Cargo test discovery.
- No concurrent queue caller was found in the traced game and audio callback
  paths. This observation does not enforce which thread may call the facades.
- `DGame::main` activates an event queue before calling C `D_DoomMain`.
  `D_DoomLoop` calls `TryRunTics` before `D_StartGameLoop`.
- `with_event_queue` in `src/game/d_event.rs` owns a thread-local
  `VecDeque<Event>` for the session. An atomic guard permits only one active
  session across threads; another session attempt returns an error.
- The five C posting facades push typed events into the Rust queue.
  `process_queued_events` pops one event at a time and releases the queue borrow
  before invoking its callback.
- C `BuildNewTic` calls Rust's `D_ProcessEvents` entry point. It checks the
  C `D_IsStoringDemo()` getter and leaves events queued when `storedemo` is
  true; otherwise it drains and dispatches them. The old
  `D_ProcessQueuedEvents` C-ABI entry point has been removed.
- `D_IsStoringDemo()` returns `int` from the C-owned `storedemo` state. No
  in-repository writer to `storedemo` was found; external writers are not ruled
  out.
- A posting call, or `D_ProcessEvents` when `storedemo` is false, without an
  active queue on its thread panics inside an `extern "C"` function and aborts
  the process. The traced game path calls these functions within the session;
  direct calls can occur outside it.
- `I_Quit` and `I_Error` call C `exit`; normal Rust stack destruction cannot
  be assumed on those paths.
- The former 64-slot ring and raw `D_PostEvent` interface have been removed.
  The deque does not have the ring's fixed-capacity overflow loss.
- C's `event_t` contains an `int` type and five `int` payload fields.
  `CEvent` represents the payload fields with `MaybeUninit<c_int>`.
  `try_to_rust` requires the fields used by the event type to be initialized
  and relies on agreement between the independently declared C and Rust tags.
- The C output initializers write these payload fields:

  | Initializer | Written payload |
  |---|---|
  | `D_InitKeyDownEvent` | `data1`–`data3` |
  | `D_InitKeyUpEvent` | `data1`–`data3`; `data2` and `data3` are zero |
  | `D_InitMouseEvent` | `data1`–`data3` |
  | `D_InitJoystickEvent` | All five fields |
  | `D_InitQuitEvent` | None |

- `From<Event>` does not provide the same output contract as the C
  initializers: for key-up it leaves `data2` and `data3` uninitialized.
- `tests/d_event.rs` exercises the posting facades without input hardware,
  mixed-type FIFO order, a large pending burst, rejection of a second session,
  and events posted during queue processing. The processing test does not
  exercise the C dispatch callback or responder policy. Tests that decode
  output cannot safely detect every uninitialized-field regression.
- `tests/dispatch.rs` tests Rust callback ordering and consumption, and contains
  an integration test for `storedemo` deferral through the queue-to-menu path.
  That integration test does not exercise `G_Responder` through production
  dispatch.
- `joystick_event_preserves_buttons_and_axes` tests the C initializer without
  hardware, using button masks derived from the C control bindings.
- In the current source, `I_InitJoystick` returns before opening a device:
  the private `usejoystick` remains zero and `joystick_guid` remains empty.
  Their configuration entries are unbound, and `I_BindJoystickVariables` is
  declared but has no in-repository implementation or caller. The existing
  event test does not exercise the joystick producer.
- `HU_Responder` reads `data1` before checking the event type. Mouse and
  joystick button masks can therefore affect its modifier handling.
- `M_Responder` consumes quit events before `G_Responder` is called, including
  in `testcontrols` mode. Queued quit events therefore do not reach
  `HU_Responder` through `D_ProcessEvents`.
- Automap sends synthetic `event_t` values directly to `ST_Responder`, outside
  the input queue. `AM_initVariables` sends an `ev_keyup` with
  `AM_MSGENTERED` in `data1`. `AM_Stop` sends an `ev_keydown` with
  `AM_MSGEXITED` in `data2`, so it enters key-down handling rather than the
  `AM_MSGEXITED` case in `ST_Responder`.

### Responder chain

After the `storedemo` gate described above, Rust drains the queue. For each
event, `dispatch_event` in `src/game/dispatch.rs` calls:

1. `M_Responder(ev)`. If it returns nonzero, the event is consumed.
2. `G_Responder(ev)`, only if the menu responder did not consume the event.

`M_Responder` and `G_Responder` return C `int`. Other C responders may still
return `boolean`, whose definition in `dmc/src/doomtype.h` is conditional.

- `tests/m_responder.rs` calls the menu responder directly. Its menu-back test
  leaves the menu open; the key-release test returns before examining menu state.
  `M_ClearMenus` is file-local and cannot be called directly by the Rust test.
- `G_Responder` handles mouse input in C but calls
  `G_ScaleMouseMotion` in `src/game/mouse.rs` for each axis. C retains the
  sensitivity and resulting motion state.
- `tests/mouse_motion.rs` tests the Rust scaling function.
  `tests/g_responder.rs` calls the C gameplay responder directly for key-release
  and mouse-input cases, using the test process's initial C game state.
- `tests/dispatch.rs` tests ordering and consumption with callbacks. Its
  integration test exercises the `storedemo` gate through the real queue-to-menu
  path; it does not exercise `G_Responder` through production dispatch.
- Within `G_Responder`, spy-mode and demo/title handling can return before the
state-specific responders. Otherwise, in `GS_LEVEL`, it tries the HUD/chat,
status-bar, and automap responders before general gameplay handling. In
`GS_FINALE`, it tries `F_Responder`. Check each caller's control flow: a
false return does not necessarily mean another handler will be called.

For any key-action report or port, record at least:

| Field | Question |
|---|---|
| Event | What is the event type, and which payload fields are relevant? For key-down, distinguish the key code (`data1`), localized character (`data2`), and typed character (`data3`). |
| Context | Which `gamestate` and overlay/substate are active? |
| Binding | What is the configured variable, and what is its current/default value? |
| Routing | Which responders run first? Which one consumes the event? |
| Effect | Does it change state immediately, queue an action, set a flag, or build a tic command? |
| Follow-through | Where is the queued action or flag processed? What state changes, and which ticker or drawer runs afterward? |

Do not equate a key binding with a guaranteed action: the same key can be intercepted by a menu, chat, automap, status bar, or finale handler. Check each responder's return value and its caller's control flow to determine what happens next.

## Input behavior entry points

Use these as starting points, not as a complete key catalog:

- **Menu navigation, menu shortcuts, and prompt callbacks:** `M_Responder` and menu callback functions in `dmc/src/doom/m_menu.c`. Defaults are in `dmc/src/m_controls.c`.
- **Demo-screen/playback input:** `G_Responder` in `dmc/src/doom/g_game.c`, including its demo/title menu activation path.
- **Gameplay input:** `G_Responder` records keys and special events; `G_BuildTiccmd` converts held keys into movement/buttons. Inspect both to understand whether an input is an immediate action or a command applied on a later game tic.
- **Pause:** key handling sets `sendpause`. `G_BuildTiccmd` normally converts
  it to a pause command, which `G_Ticker` processes. It suppresses the command
  when the menu is active, a demo is being recorded, and the game is already
  paused (`dmc/src/doom/g_game.c`).
- **Automap:** `AM_Responder` in `dmc/src/doom/am_map.c`; map bindings are in `dmc/src/m_controls.c`. Check whether the map is active, following the player, or in overlay mode before assuming a pan/zoom key is consumed.
- **Chat and HUD:** `HU_Responder` in `dmc/src/doom/hu_stuff.c`; check `chat_on` and network/player conditions.
- **Cheats:** many cheat sequences are recognized in `ST_Responder` in
  `dmc/src/doom/st_stuff.c`. They can mutate player state; whether they consume
  the key event depends on the return path.
- **Finale cast:** `F_Responder` delegates to `F_CastResponder` when
  `finalestage` is `F_STAGE_CAST`. The cast handlers exist, but the current
  source has no transition into that stage (`dmc/src/doom/f_finale.c`).
- **Menus and controller/mouse navigation:** `M_Responder` can translate joystick and mouse input into menu actions; keyboard-only analysis will not cover all menu transitions.

## Porting and verification guidance

- Keep **event recognition**, **action scheduling**, and **action execution** distinct when porting. A C handler that sets `gameaction` is not equivalent to the function that later executes that action.
- Identify shared globals read/written by the function, including state variables, player state, menu flags, and demo/network flags. Decide explicitly how the Rust port will represent and access them.
- At an FFI boundary, verify argument layout, integer widths, ownership/lifetime, nullability, symbol definition, and which implementation the linker selects. Do not infer ABI compatibility from a successful run alone.
- Preserve responder ordering and “consumed” behavior. A change in return value can cause the same event to trigger another handler.
- Prefer focused tests for state transitions and key routing. Where global state makes unit testing difficult, isolate a small pure decision function or define an explicit integration validation step.
- Run the narrowest useful test/build first, then broader validation. The README documents the project’s Cargo build/run steps and SDL/WAD prerequisites; do not assume a WAD is needed for compile-only tests.
- Record uncertain or mode-dependent behavior as such. Update this document only after checking the current implementation and its callers; source code remains authoritative.
