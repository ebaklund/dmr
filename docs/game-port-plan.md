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

- `src/game/d_event.rs` contains the C-facing event ring used by C input
  producers and the C dispatcher.
- `src/game/event.rs` defines a variant-specific Rust `Event` and an
  `EventQueue` based on `VecDeque<Event>`. The queue is not yet connected to
  the active C-facing queue.
- `src/game/d_event.rs` defines a C-facing `EventType` with a `TryFrom<i32>`
  conversion based on `num-derive`. Its C-facing `CEvent` represents payload
  fields as `MaybeUninit<i32>`. Conversions between that representation and
  the idiomatic Rust event exist in both directions; `try_to_rust` is unsafe.
  These conversions are not used by the active queue.
- `dmc/src/doom/d_main.c` owns event dispatch. It checks `storedemo`, sends
  events to the menu first, and sends unconsumed events to gameplay.
- Input producers use variant-specific, by-value posting interfaces.
  Temporary C adapters construct `event_t` values and forward them to the
  existing ring.
- `D_InitQuitEvent`, `D_InitKeyDownEvent`, and `D_InitKeyUpEvent` initialize
  C events and are used by their respective posting adapters.
- The key-down integration test in `tests/d_event.rs` depends on initialization
  that it cannot safely verify. Build and test results for this change are
  not yet known.
- The joystick and quit adapter tests call C, but do not exercise SDL or the
  input producers.


**Before connecting `VecDeque<Event>` to the live path:**
- Prepare C output initializers so Rust can reconstruct caller-owned events
  using C's event tags. Quit, key-down, and key-up initializers exist and are
  used by their posting adapters; mouse and joystick remain.
- Account for unknown types while the raw posting interface remains. Current
  game producers post only known kinds.
- Integrate the growing `VecDeque<Event>` without reproducing the ring's
  overflow behavior. `D_PopEvent` currently writes into caller-provided storage.
- Select the next independently verifiable step from the unresolved items.
  Keep representation, transport, dispatch, and game-loop policy separate;
  do not combine queue integration with dispatcher migration.

See [Queue and FFI boundary](game-technical-overview.md#queue-and-ffi-boundary)
for the source observations behind these checks.

## Cross-cutting issues to address separately

These are source-observed issues or risks, not completed work packages:

- **OPL queue destruction:** `dmc/opl/opl_queue.h` declares
  `OPL_Queue_Destroy(void **)`, and `dmc/opl/opl_sdl.c` passes the address of
  the queue pointer. `src/sound/opl_queue.rs` treats the argument as the
  allocation itself. This risks an invalid free on shutdown. Investigate and
  resolve this separately before relying on that shutdown path.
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
