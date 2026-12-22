
# Purpose
This file is intended to serve as an index into the project repo to reduce search work. This file shall be keept as a compact navigation table: subsystem, key Rust and C paths, important declarations or entry points, relevant tests, and the corresponding overview section. It should point to details, not restate them.

## Recap
When the user asks for a "recap", it is expected that the agent evaluate if there is new information that should be cached in this file. If there is, the new information must be presentes as cut-and-paste snippets for the user.
The snippets must come with line number for where to paste or replace, and snippets must be presented in descending order with respect to line number.

## Index

| Subsystem | Rust | C | Tests | Overview |
|---|---|---|---|---|
| Events | Event type and `VecDeque` queue: `src/game/event.rs`; C facade and event types: `src/game/d_event.rs` (`EventType`, `TryFrom<i32>`, `D_PostEvent`, `D_PopEvent`) | Declaration: `dmc/src/d_event.h`; producers: `dmc/src/i_input.c` (`I_HandleKeyboardEvent`, `I_HandleMouseEvent`, `I_ReadMouse`), `dmc/src/i_joystick.c` (`I_UpdateJoystick`), `dmc/src/i_video.c` (`I_GetEvent`); dispatch: `dmc/src/doom/d_main.c` (`D_ProcessEvents`) | Tests in `src/game/event.rs` and `src/game/d_event.rs` | [Input event path](game-technical-overview.md#input-event-path) |
| Event responders | — | HUD: `dmc/src/doom/hu_stuff.c` (`HU_Responder`); automap notifications: `dmc/src/doom/am_map.c` (`AM_initVariables`, `AM_Stop`); status bar: `dmc/src/doom/st_stuff.c` (`ST_Responder`) | — | [Input event path](game-technical-overview.md#input-event-path) |
