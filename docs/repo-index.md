
# Purpose
This file is intended to serve as an index into the project repo to reduce search work. This file shall be keept as a compact navigation table: subsystem, key Rust and C paths, important declarations or entry points, relevant tests, and the corresponding overview section. It should point to details, not restate them.

## Recap
When the user asks for a "recap", it is expected that the agent evaluate if there is new information that should be cached in this file. If there is, the new information must be presentes as cut-and-paste snippets for the user.
The snippets must come with line number for where to paste or replace, and snippets must be presented in descending order with respect to line number.

## Index

| Subsystem | Rust | C | Tests | Overview |
|---|---|---|---|---|
| Events | Type and `VecDeque` alias: `src/game/event.rs`; session, queue, posting facades, and Rust `D_ProcessEvents` entry: `src/game/d_event.rs`; responder ordering: `src/game/dispatch.rs`; session entry: `src/game/d_game.rs` | Declarations: `dmc/src/d_event.h`, `dmc/src/doom/d_main.h`; initializers: `dmc/src/d_event.c`; `storedemo` getter: `D_IsStoringDemo` in `dmc/src/doom/d_main.c`; producers: `dmc/src/i_input.c`, `i_joystick.c`, `i_video.c`; caller: `BuildNewTic` in `dmc/src/d_loop.c` | `src/game/event.rs`, `src/game/d_event.rs`, `tests/d_event.rs`, `tests/dispatch.rs` | [Queue and FFI boundary](game-technical-overview.md#queue-and-ffi-boundary) |
| Event responders | Menu-first ordering: `src/game/dispatch.rs`; mouse-motion scaling: `src/game/mouse.rs` | Menu: `dmc/src/doom/m_menu.c` (`M_Responder`); gameplay: `dmc/src/doom/g_game.c` (`G_Responder`); HUD: `dmc/src/doom/hu_stuff.c` (`HU_Responder`); automap notifications: `dmc/src/doom/am_map.c` (`AM_initVariables`, `AM_Stop`); status bar: `dmc/src/doom/st_stuff.c` (`ST_Responder`) | `tests/dispatch.rs`, `tests/m_responder.rs`, `tests/g_responder.rs`, `tests/mouse_motion.rs` | [Responder chain](game-technical-overview.md#responder-chain) |
| Keyboard input | Localized and vanilla shifted-key mappings, with C facades: `src/game/keyboard.rs` | `I_HandleKeyboardEvent`, `TranslateKey`, `GetTypedChar`: `dmc/src/i_input.c` | `tests/keyboard_mapping.rs` | [Queue and FFI boundary](game-technical-overview.md#queue-and-ffi-boundary) |
| Mouse input | Wheel, button, and motion event production, acceleration, and C facades: `src/game/mouse.rs` | SDL polling gate: `dmc/src/i_video.c` (`I_StartTic`); button translation and motion sampling: `dmc/src/i_input.c`; facade declarations and wheel positions: `dmc/src/i_input.h`; control defaults: `dmc/src/m_controls.c` | `tests/mouse_wheel.rs`, `tests/mouse_button.rs`, `tests/mouse_motion_event.rs`; `tests/mouse_acceleration.rs` followed by a trailing space | [Queue and FFI boundary](game-technical-overview.md#queue-and-ffi-boundary) |
| OPL shutdown | Queue allocation and destruction: `src/platform/sound/opl_queue.rs`; module declarations: `src/platform.rs`, `src/platform/sound/mod.rs` | Queue declarations: `dmc/opl/opl_queue.h`; SDL initialization and shutdown: `dmc/opl/opl_sdl.c`; driver entry: `dmc/opl/opl.c` | `tests/opl_shudown.rs` | — |
