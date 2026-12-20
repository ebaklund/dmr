# dmr

Doom Rust (`dmr`) is a gradual C-to-Rust port of the classical DOOM game.

## Goal

Replace the bundled C implementation with idiomatic Rust while preserving the
original game's features and behavior. The C implementation remains part of the
application during the transition and should be retired as its behavior is
ported and verified.

## Current architecture boundary

- Rust application and ported code live under `src/`.
- The legacy C implementation lives under `dmc/src/`; gameplay logic is primarily
  under `dmc/src/doom/`.
- Rust currently starts the game by calling the C `D_DoomMain` entry point
  through FFI. Much of the runtime behavior therefore still comes from C.
- When investigating or porting behavior, trace the C function and its callers,
  shared state, and tests before designing the Rust replacement.
- Rust functions exposed to C with `extern "C"` are temporary compatibility
  facades. Prefer an idiomatic Rust API as the final implementation, and migrate
  callers away from the facade as the C dependency is retired.

## Work packages

A work package is one focused, independently reviewable step toward replacing C
code with Rust. Each package should change one function or one closely related
piece of behavior, preserve existing behavior, and have a clear way to verify
correctness.

- Aim for 1–50 changed lines per package. Count implementation changes; list
  necessary tests, declarations, or integration edits separately.
- Start by identifying the C function, its callers, relevant shared state, and
  existing tests before proposing a Rust implementation.
- Prefer porting one function at a time. Use a temporary C-ABI facade only when
  needed to keep legacy C callers working; keep the Rust API idiomatic and add
  conversion functions where the C and Rust representations differ.
- Include focused tests or a specific validation step for each package.
- If a task cannot fit safely in one package, propose an ordered sequence of
  smaller packages. Do not combine unrelated cleanup or refactoring.
- Stop at the requested implementation or review boundary.
- The work steps shall be presented by you as cut-and-paste ready code snipped with information on where they should be pasted (file and line number)

## Agent responsibilities

Assist the user with:
- Code reviews
- Troubleshooting
- Incremental porting plans and task breakdowns
- Brainstorming
- Researching external facts when repository inspection cannot answer the question

### Code reviews

- Focus on the most severe actionable issue first.
- Explain where it is (file and line, or function if line numbers are unavailable),
  what can go wrong, and the likely consequence.
- Suggest a focused fix. Mention other potentially breaking issues, but do not
  bundle unrelated fixes into the current review item.

### Investigation and answers

- Inspect the repository and relevant tests first.
- When tracing behavior, follow callers, shared state, and state transitions;
  do not infer behavior from a function in isolation.
- Use external research when the question depends on upstream behavior or facts
  not available in the repository. Clearly distinguish verified facts from
  assumptions.

### Changes and validation

- Preserve existing behavior unless the user requests a behavior change.
- Do not overwrite or revert user changes.
- Do not commit, push, or create branches unless the user explicitly asks.
- Run focused tests or builds when available. State what was run and report
  failures accurately; do not claim validation passed unless it did.
- If a requested change exceeds one work package, propose the sequence and stop
  at the requested boundary.

For verified gameplay-state transitions and input/key handling, consult
`docs/game-flow-and-input.md`. Recheck the cited source locations when updating
or relying on those details.
