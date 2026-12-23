
# Purpose
This file is intended to serve as an index into the project repo to reduce search work. This file shall be keept as a compact navigation table: subsystem, key Rust and C paths, important declarations or entry points, relevant tests, and the corresponding overview section. It should point to details, not restate them.

## Recap
When the user asks for a "recap", it is expected that the agent evaluate if there is new information that should be cached in this file. If there is, the new information must be presentes as cut-and-paste snippets for the user.
The snippets must come with line number for where to paste or replace, and snippets must be presented in descending order with respect to line number.

## Index

| Subsystem | Rust | C | Tests | Overview |
|---|---|---|---|---|
| Events | Type and `VecDeque` queue: `src/game/event.rs`; facade: `src/game/d_event.rs` (`D_PostEvent`, `D_PostQuitEvent`, `D_PostJoystickEvent`, `D_PopEvent`, `write_c_event`) | Declarations: `dmc/src/d_event.h`; initializers and remaining posting adapters: `dmc/src/d_event.c`; producers: `dmc/src/i_input.c`, `i_joystick.c`, `i_video.c`; ordering: `BuildNewTic` in `dmc/src/d_loop.c`; dispatch: `D_ProcessEvents` in `dmc/src/doom/d_main.c` | `src/game/event.rs`, `src/game/d_event.rs`, `tests/d_event.rs` | [Queue and FFI boundary](game-technical-overview.md#queue-and-ffi-boundary) |
| Event responders | — | HUD: `dmc/src/doom/hu_stuff.c` (`HU_Responder`); automap notifications: `dmc/src/doom/am_map.c` (`AM_initVariables`, `AM_Stop`); status bar: `dmc/src/doom/st_stuff.c` (`ST_Responder`) | — | [Input event path](game-technical-overview.md#input-event-path) |
