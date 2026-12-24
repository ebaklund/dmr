# Doom Rust port: progress plan

## Purpose

Replace the bundled C implementation with idiomatic Rust while preserving
the behavior and features of this application. Keep the application working
throughout the transition.

This is a roadmap and progress record, not a substitute for the source code.
Recheck the relevant source, callers, shared state, and tests before choosing
or implementing a work package.

## How to use this plan

When asked for the next work package:

1. Read the current checkpoint and the relevant sections of
   `docs/game-technical-overview.md` and `docs/repo-index.md`. Do not assume
   that an earlier proposal has been implemented or verified.
2. Continue the active workstream unless a prerequisite or a more urgent
   compatibility or safety issue must be addressed first.
3. Recheck the current source, C behavior, callers, shared state, and tests
   relevant to the selected package. Separate distinct responsibilities before
   designing the Rust boundary. Expand the investigation when needed, but do
   not repeat a broad trace merely to reconstruct information already recorded
   in the documentation. Apply the same restriction to delegated work.
4. Identify the capability needed. Consider the standard library, existing
   dependencies, and suitable established libraries before proposing custom
   code. Check behavioral differences, not just API similarity.
5. Choose one small, independently verifiable step. If the desired behavior
   needs several steps, present their order and stop at the requested boundary.
6. Provide complete, copy-and-paste-ready changes and a focused validation
   step, as required by `AGENTS.md`.
7. Once a change is actually made, update the relevant checkpoint with what
   changed and the evidence available. A proposal is not completed work.

Follow the work-package size, test design, naming, investigation, and snippet
rules in `AGENTS.md`. Do not redesign or restart the whole roadmap for every
package.

### Status and evidence

Use these statuses for checkpoints:

- **Not started:** no relevant implementation has been established.
- **In progress:** some implementation exists, but the checkpoint is incomplete.
- **Blocked:** a specific prerequisite or unresolved issue prevents progress.
- **Complete:** the checkpoint's implementation and verification criteria have
  been met.

For each changed checkpoint, record the relevant files and distinguish:

- **Implemented:** what the source currently does.
- **Verified:** the actual tests, build, or runtime checks performed and their
  results.
- **Outstanding:** missing behavior, compatibility questions, or failed checks.

Do not mark a phase complete merely because Rust files or FFI functions exist.
Remove stale claims or update them when the source changes. Keep detailed
investigation notes in a dedicated document when they would make this plan
hard to scan.

## Porting boundary

For each behavior, keep these responsibilities distinct:

1. The idiomatic Rust implementation owns the Rust behavior and API.
2. A temporary Rust C-ABI facade adapts representations and ownership when
   legacy C callers still need it.
3. The C declaration describes the facade expected by those callers.
4. The old C implementation is retired when its behavior has been replaced
   and verified. Some behavior may already have been removed from C.

Do not add a facade where no C caller needs one. Do not retire a facade until
its C callers have migrated. Check layout, initialization, ownership,
lifetimes, calling conventions, and error behavior at each boundary.

For events, the intended separation is:

- `src/game/event.rs`: idiomatic event transport.
- `src/game/d_event.rs`: temporary C-ABI compatibility.
- `dmc/src/d_event.h`: C declarations while C callers remain.
- Event dispatch and game-loop policy: separate responsibilities, not part of
  the queue.

## Current checkpoint

### Active workstream: events — in progress

**Source-observed implementation:**

- `src/game/event.rs` defines the variant-specific `Event` and
  `EventQueue = VecDeque<Event>`.
- `src/game/d_event.rs` owns the live thread-local queue during a session.
  The five posting facades push typed events; Rust drains the queue and uses
  C output initializers before dispatch. The old ring, `D_PostEvent`, and
  `D_PopEvent` are gone.
- `DGame::main` activates the queue before entering C. An atomic guard rejects
  a second active session; facade calls without a queue on their thread abort.
- C `BuildNewTic` calls Rust's `D_ProcessEvents` entry point. Rust checks the
  C `D_IsStoringDemo()` getter before draining; the C-owned `storedemo` state
  remains in `dmc/src/doom/d_main.c`.
- Rust drains the queue using C output initializers, then
  `src/game/dispatch.rs` applies menu-first responder ordering. Both responders
  remain in C.
- `G_Responder` delegates mouse-motion scaling to `src/game/mouse.rs`;
  mouse state and the rest of the responder remain in C.
- C `I_HandleMouseEvent` delegates wheel press-and-release production to
  `src/game/mouse.rs` and retains the resulting button state. The former C
  `MapMouseWheelToButtons` function has been removed. `tests/mouse_wheel.rs`
  exercises the Rust facade and queue.
- C validates and translates SDL mouse-button numbers, then delegates the
  button-state update and event posting to `src/game/mouse.rs`. C retains the
  resulting mask. `tests/mouse_button.rs` exercises the Rust facade and queue.
- `I_ReadMouse` uses Rust's `accelerate_mouse` through `I_AccelerateMouse`
  for both axes. The old C acceleration functions are gone. SDL acquisition,
  Y reversal, and motion event posting remain in C.
- C `I_HandleKeyboardEvent` delegates localized-key selection to
  `src/game/keyboard.rs`. C `GetTypedChar` delegates vanilla shifted-key
  mapping there as well; the former C shift table has been removed.
  `tests/keyboard_mapping.rs` contains focused tests for both mappings and
  their C facades.
- The old `D_ProcessQueuedEvents` C-ABI entry point has been removed.
- Integration tests cover the posting facades, FIFO, a large burst,
  second-session rejection, and posting during queue processing.
- `tests/dispatch.rs` tests responder ordering and consumption with callbacks
  and contains an integration test for `storedemo` deferral through the
  queue-to-menu path. It does not exercise `G_Responder` through production
  dispatch.
- `M_Responder` and `G_Responder` return C `int`. Their direct-call tests are
  in `tests/m_responder.rs` and `tests/g_responder.rs`.

**Outstanding:**

- Verify the queue, dispatch, mouse, and keyboard changes with
  `cargo test --test dispatch`, `cargo test --test d_event`,
  `cargo test --test mouse_motion`, `cargo test --test mouse_wheel`,
  `cargo test --test mouse_button`, `cargo test --test mouse_acceleration`,
  `cargo test --test g_responder`, `cargo test --test keyboard_mapping`,
  a build, and an appropriate game run. The last reported build failed
  because `I_LocalizedKey` was undeclared in C. Its declaration is now
  present; subsequent results have not been reported.
- Assess the abort behavior of facade calls outside the active queue thread.
- Preserve the C initializer contracts while C responders remain, especially
  the zeroed key-up fields. Avoid decoding uninitialized payloads or assuming
  independently declared C and Rust event tags agree.
- Migrate the remaining C responders while preserving menu-first consumption
  and the C-owned `storedemo` behavior. Investigate any external `storedemo`
  writer before migrating ownership of that state.

See [Queue and FFI boundary](game-technical-overview.md#queue-and-ffi-boundary)
for the source observations behind these checks.
### Next package to investigate: mouse-motion event production

1. Verify the acceleration port first. Run `cargo test --test mouse_acceleration`
   and `cargo build` from the repository root after correcting the test filename.
   Record the results; the arithmetic tests do not verify C's axis wiring.
2. Move the conversion from one raw relative-motion sample to an optional
   `Event::Mouse` into safe Rust, reusing `accelerate_mouse`. Keep SDL polling,
   focus gating, the button mask, and the source of both axes' settings in C.
   Pass the sample and settings by value. Replace `I_AccelerateMouse` rather
   than adding a second facade alongside it. Leave the queue unchanged.
3. Verify that a raw zero pair posts nothing, that a nonzero sample posts
   exactly one event with the same mask, and that X and Y use distinct
   settings with Y reversed. Keep the zero check before acceleration: a
   nonzero raw sample still posts if its transformed deltas are both zero.
   Use a hardware-free Rust test. Preserve the existing order: button and
   wheel events are polled before the motion sample, then dispatch runs.
4. Once C no longer calls `D_PostMouseEvent`, retire its C export and header
   declaration. Check `src/game/mouse.rs` (button and wheel callers) and
   `tests/d_event.rs` (the direct FFI call) before dropping the symbol. Use
   typed Rust posting for the remaining callers. If this exceeds the motion
   package's review budget, make it the immediate follow-up.

Do not move SDL into Rust or migrate acceleration settings for this slice.
`v_video.c` reads the horizontal settings for the mouse-speed display, and
`M_Mouse` can normalize a negative vertical factor. Those are separate callers
to account for before changing settings ownership.

## Cross-cutting issues to address separately

These are source-observed issues or risks, not completed work packages:

- **OPL song stop:** `AdvanceTime` in `dmc/opl/opl_sdl.c` removes a callback
  from the queue before acquiring the callback mutex. Meanwhile,
  `I_OPL_StopSong` can acquire that mutex, clear the remaining queue, and free
  the callback's track data. The already-popped callback can then run with a
  freed track pointer. This is a source-observed possible use-after-free during
  song changes; it has not been reproduced by a test.
- **OPL shutdown:** The queue destruction boundary now passes `void *` by
  value, and the OPL-owned-audio shutdown branch resets `callback_queue` to
  `NULL` after destroying it. `tests/opl_shudown.rs` contains queue and
  OPL-owned-audio shutdown tests; their results are not yet known. Run the
  normal test command and verify the shutdown path before relying on it.
  When SDL_mixer was already open, shutdown does not destroy the queue.
  Also investigate callback lifetime: initialization registers a post-mix
  callback, while shutdown calls `Mix_HookMusic(NULL, NULL)` and destroys
  the callback mutexes.
- **Bounding-box boundary:** `src/basics/m_bbox.rs` interprets C storage as
  `BBox`, but `BBox` in `src/basics/bbox.rs` has no explicit C representation.
  Check the C layout and initialization path before relying on this boundary.
- **Fixed-point division:** `src/basics/m_fixed.rs` returns `i32::MAX` in
  both overflow sign branches and uses `abs()` on signed inputs. Trace the
  intended behavior and edge cases before proposing a correction.
- **WAD parsing:** `src/app/app.rs` requires `Wad::new` to succeed before
  entering C, although C loads its own resources. The Rust parser reads seven
  of the eight name bytes and directly slices input buffers; errors or panics
  can prevent startup. Investigate format and error behavior before changing it.

Prioritize a concrete safety or compatibility blocker when it affects the
current work or a validation path. Do not combine unrelated corrections into
an event package.

## Roadmap

These areas overlap and may progress incrementally. Their order expresses
dependencies, not a requirement to finish an entire area before touching the
next. Each area must be decomposed into focused work packages when selected.

### 1. Foundations and compatibility — in progress

- Establish reliable tests and build/runtime validation without changing
  unrelated behavior.
- Review existing Rust/C boundaries and shared primitives as they are used:
  representation, initialized values, ownership, callback lifetimes, and
  error handling.
- Address the separate cross-cutting issues above in appropriately scoped
  packages.

**Checkpoint:** Migrated foundations have focused tests and documented
compatibility at every remaining C boundary.

### 2. Startup, arguments, and configuration — in progress

- Trace startup and shutdown, argument handling, configuration loading and
  saving, resource selection, and initialization order.
- Port responsibilities separately, preserving observable defaults, errors,
  configuration behavior, and initialization dependencies.
- Current source starts in Rust and calls C `Z_Init` and `D_DoomMain` through
  `src/game/d_game.rs`. `src/app/app.rs` constructs a Rust `Wad`, but passes
  the IWAD path to C; Rust's parsed fullscreen setting is not passed there.

**Checkpoint:** Rust coordinates the migrated startup and shutdown paths;
remaining C calls and configuration behavior are accounted for and tested.

### 3. Resources and memory ownership — in progress

- Trace IWAD/PWAD discovery, file handling, lump ordering and lookup,
  caching, and resource lifetimes through `dmc/src/w_*.c` and their callers.
- Develop and verify Rust parsing and resource APIs incrementally; preserve
  name handling, override order, caching behavior, and ownership visible to
  existing callers.
- Migrate zone allocation and dependent ownership only after their users and
  lifetime requirements are understood.

**Checkpoint:** Runtime consumers use verified Rust resource and memory
  ownership paths; remaining C-facing storage contracts are explicit.

### 4. Platform, input, timing, and video — not started

- Trace SDL initialization, window/video behavior, input production, clocks,
  and platform shutdown.
- Port each service behind Doom-facing contracts and the game-engine adapter,
  preserving its interactions with events and the game loop.
- Evaluate existing libraries against this project's behavior and dependency
  constraints before selecting an implementation.

**Checkpoint:** Migrated platform services initialize, operate, and shut down
correctly in the application, with input and timing behavior checked.

### 5. Events and dispatch — in progress

- Complete the active event work described above.
- Migrate dispatch separately from transport, preserving responder order,
  consumption, and the `storedemo` condition.
- Migrate producers and consumers incrementally, then retire the facade and
  declaration when no C callers remain.

**Checkpoint:** Input reaches the same responders under the same conditions,
and the event queue and dispatcher are owned by Rust.

### 6. Game loop, game state, and demos — not started

- Trace ticking, rendering scheduling, state transitions, deferred actions,
  demos, pause behavior, and relevant multiplayer/network paths in the
  current source.
- Port scheduling and state transitions in small steps, keeping event
  recognition, action scheduling, and action execution distinct.
- Use `docs/game-technical-overview.md` as a source map and recheck its cited
  source before relying on it.

**Checkpoint:** The migrated loop preserves state progression and timing,
including the demo and input paths that the application supports.

### 7. World and gameplay simulation — not started

- Trace level loading, map data, player state, thinkers, movement, collision,
  enemies, weapons, interactions, and game rules.
- Port foundational types and isolated behaviors before the systems that
  depend on them. Move the game-world model toward ECS while preserving update
  order, fixed-point behavior, and shared state transitions.

**Checkpoint:** Representative gameplay and level transitions behave as
  before, with focused tests for migrated simulation rules.

### 8. Rendering and 2D presentation — not started

- Trace resource dependencies, view setup, world rendering, sprites,
  textures, palette handling, screen drawing, and wipes.
- Port data preparation and rendering responsibilities incrementally without
  coupling them unnecessarily to platform window management.

**Checkpoint:** The migrated renderer produces the expected presentation for
  representative scenes and transitions.

### 9. Menus, HUD, automap, and game screens — not started

- Trace menu and responder behavior, HUD/status display, automap,
  intermission, finale, and title/demo screens.
- Port state, input handling, and presentation in focused steps while
  preserving routing and interaction with the game loop.

**Checkpoint:** Representative navigation, overlays, and screen transitions
  behave as before, including input consumption.

### 10. Sound and music — in progress

- Trace sound and music selection, playback, OPL and PC-speaker support,
  callbacks, synchronization, and shutdown.
- Resolve the OPL destruction boundary separately, then migrate sound
  responsibilities according to their actual dependencies and callers.

**Checkpoint:** Migrated sound paths preserve supported playback and shut
  down safely; callback ownership and synchronization are verified.

### 11. Remaining services and C retirement — not started

- Inventory remaining compiled C functionality, including configuration,
  file and utility services, compatibility/data modifications, and any
  other behavior still reached by the application.
- Migrate remaining callers and shared state in small packages. Remove a C
  implementation, declaration, facade, dependency, or build input only
  after its users have migrated and its replacement has been verified.
- Update build configuration, documentation, and prerequisites to reflect
  the resulting application.

**Checkpoint:** No application behavior depends on the bundled C
implementation, the C build inputs and obsolete compatibility facades are
removed, and the Rust application passes the agreed validation.

## Validation

For each work package:

1. Verify the affected source path and callers, including any C/Rust boundary.
2. Run focused tests and a build when available; report the actual commands
   and results. A Rust-only facade test does not by itself verify C callers.
3. Where appropriate, exercise the application and the affected behavior,
   including initialization and shutdown. Record the environment and any
   unavailable checks.
4. Expand to broader tests and representative gameplay checks as dependencies
   migrate. Compare observable behavior, not just successful compilation.

Before a game run, identify and isolate writable configuration and other
persistent data. The current C startup registers configuration saving on exit;
an ordinary run can write configuration files. Do not assume a run is
non-destructive.

Do not claim completion from a proposal, an existing binary, a successful
compile alone, or an unperformed test.
