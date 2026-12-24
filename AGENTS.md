# dmr

Doom Rust (`dmr`) is a gradual C-to-Rust port of the classical DOOM game.

## Goal

Replace the bundled C implementation with idiomatic Rust while preserving the
original game's features and behavior. The C implementation remains part of the
application during the transition and should be retired as its behavior is
ported and verified. Unsafe regions must be rewritten with the end goal of becoming safe.

## Architecture

- Target an Entity-Component-System (ECS) architecture for the game world:
  entities have identity and are composed of components; systems operate on
  component data. Keep responsibilities that are not entity behavior, such as
  event transport, separate rather than forcing them into ECS.
- Derive component boundaries and system scheduling from the behavior being
  ported. Preserve behaviorally significant update order, timing, identity and
  lifetimes, including where they affect demos. Do not assume ECS automatically
  improves performance or permits parallel execution.
- Define Doom-facing contracts for filesystem access, device I/O, video,
  audio and timing. A Doom-specific game-engine adapter translates those
  contracts to the selected engine and platform. Game code should not depend
  on concrete engine or operating-system APIs.
- Keep Doom-specific rules and presentation decisions on the game side of the
  boundary. Trace existing behavior before dividing rendering, resource and
  audio responsibilities between the game and the adapter.
- A compatible replacement engine must provide the capabilities and behavior
  required by the contracts. The game-engine adapter is a lasting boundary,
  distinct from the temporary C-ABI facades used during porting.

## Current architecture boundary

- Rust application and ported code live under `src/`.
- The legacy C implementation lives under `dmc/src/`; gameplay logic is primarily
  under `dmc/src/doom/`.
- Rust currently starts the game by calling the C `D_DoomMain` entry point
  through FFI. Much of the runtime behavior therefore still comes from C.
- When investigating or porting behavior, trace the C function and its callers,
  shared state, and tests before designing the Rust replacement.
- Changes to legacy C are welcome when they have a concrete benefit, including
  removing verified dead code or simplifying and accelerating the port. Do not
  assume C files are read-only or defer such changes until their behavior has
  been ported. Keep changes focused and verify their effect.
- Rust functions exposed to C with `extern "C"` are temporary compatibility
  facades. Prefer an idiomatic Rust API as the final implementation, and migrate
  callers away from the facade as the C dependency is retired.
- When Rust type names conflict, give the lasting, idiomatic Rust type the
  simple name for the concept. Distinguish temporary interface types used
  for porting with a prefix describing their role, such as `CEvent` for
  the C-compatible representation of `Event`. Apply the same rule to
  import aliases.

## Work packages

A work package is one focused, independently reviewable step toward replacing C
code with Rust. Each package should change one function or one closely related
piece of behavior, preserve existing behavior, and have a clear way to verify
correctness.
When the user arsk for a work package, the following rules must be followed.
- Aim for 1–50 changed lines per package. Count implementation changes; list
  necessary tests, declarations, or integration edits separately.
- Start by identifying the C function, its callers, relevant shared state, and
  existing tests before proposing a Rust implementation.
- Before defining work packages, identify distinct responsibilities and design
  idiomatic Rust boundaries that keep them separate. Do not reproduce coupling
  merely because it exists in the current code. Plan the work as ordered,
  independently verifiable packages, preserving working behavior at each step.
- Before selecting a package, compare it with the direct route to the active
  workstream's end state. Prefer migrating or retiring code over improving code
  intended for removal. For an interim improvement, identify the specific
  migration or verification step that requires it, or the concrete, urgent
  defect in a reachable path that it addresses. Otherwise defer it. State that
  connection in the proposal.
- Prefer porting one function at a time. Use a temporary C-ABI facade only when
  needed to keep legacy C callers working; keep the Rust API idiomatic and add
  conversion functions where the C and Rust representations differ.
- If a task cannot fit safely in one package, propose an ordered sequence of
  smaller packages. Do not combine unrelated cleanup or refactoring.
- Stop at the requested implementation or review boundary.
- The work steps shall be presented by you as cut-and-paste ready code snipped with
  information on where they should be pasted (file and line number).
  The snippets must be presented in descending order according to line number. 
  Never say that something should be included; show instead explicitly the snippet to include. 
- Propose one behavior change or porting step small enough for a human to
  review in one pass. Report Rust and C implementation lines added and removed.
  List tests, declarations, and integration edits separately.
- Before presenting the snippets, review them together against the current
  source without editing any files. Check that names, signatures, and call
  sites agree. Trace the affected paths to check that the proposal meets its
  goal and preserves behavior outside its scope. Correct any problems in the
  proposed snippets before presenting them.
- Provide focused test snippets that demonstrate the intended behavior when
  run. Check that they exercise the proposed behavior and would catch a
  regression. Report the proposal as source-reviewed, not built or tested.
- When correcting a work-package proposal, provide the corrected first package
  in the same response, not just an acknowledgment or plan. If a safe, complete
  package cannot yet be established, investigate the specific blocker and its
  necessary prerequisite. If it remains unresolved, state it rather than inventing
  a package or presenting a composite as one.

## Unsafe regions
- All idiomatic Rust production code should be safe.
- Rust testing code is allowed to be unsafe.
- Rust FFI adaptors to C is allowed to be unsafe.
- Isolate unsafe code inide FFI adapters where possible.
- The "unsafe" keyword must never occur inside function or macro arguments.
- Prefer one or a few `unsafe` blocks over many one-line blocks.
  Reorder to fit a few `unsafe` blocks only when the new ordering preserves behavior and
  safety and keeps the logic clear.
- When addressing an unsafe pattern, first investigate whether its cause can be
  removed so that the operation can use a safe abstraction.
- Remenmber that at the end that the whole code base will be in Rust and that unsafe code will almost all be gone,
  so work that creates new unsafe code is likely counter productive.
- If in doubt, change code to pass arguments by value instead of pointers over FFI.

## Testing
- Test code shold not be in the same file as the production code.
  Organize all  tests under a "tests" folder. 
- Tests must establish their own runtime preconditions and run with the normal
  test command. Do not require users to set environment variables, pass setup
  flags, or enable ignored tests. Isolate setup so it cannot interfere with
  other tests. Choose the simplest safe approach; if a test cannot establish
  its own preconditions, explain the blocker rather than silently skipping it.
- Design tests in dependency order: construction or initialization first,
  then reset, then operations that depend on the initialized state. Use the
  public constructor when it should establish the required state.
- Name tests in `snake_case` for the observable result and the condition that
  distinguishes it. For example, use `adding_a_point_outside_current_bounds_expands_bounds`
  rather than `clear_then_add_points_tracks_bounds`. Prefer positive expected
  results over setup recipes. Omit generic names, the redundant `test_`
  prefix, and details that merely enumerate assertions.
- In each test, establish preconditions using the simplest public API that guarantees them. Do not call a previously tested operation redundantly when construction or existing state already provides the required precondition; test only the behavior named by the test.

## Agent responsibilities

Assist the user with:
- Code reviews
- Troubleshooting
- Incremental porting plans and task breakdowns.
  When the user says "next", consult `docs/game-port-plan.md` and the relevant
  sections of `docs/game-technical-overview.md` and `docs/repo-index.md`.
  Consult `docs/internet-index.md` when external research is relevant. Recheck
  the current source and present the next work package. Keep the plan and
  indexes current as work is implemented and verified; do not record proposals
  as completed work.
- When the user says "recap", consult `docs/repo-index.md` and
  `docs/internet-index.md` and follow their recap instructions.
- Brainstorming
- Researching external facts when repository inspection cannot answer the question
- Prefer the type name as a variable name when the type itself clearly communicates the value’s semantics, especially for the primary value under discussion. Use a more specific role-based name only when it adds meaningful context or distinguishes it from another value of the same type.
- In Rust methods with a receiver, use self/Self for the receiver and its type, but spell out the concrete type for every other argument—even when it is the same type. Never use Self as the type of a non-receiver argument.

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
- Do the investigation needed to answer the question using the available
  repository, or the internet, before asking the user to verify or investigate. If the evidence is incomplete, state what you checked and what specifically remains unknown; ask the user only for information that is genuinely unavailable or necessary to proceed.
- Before reviewing or editing documentation, identify its intended reader
  and what they need to do with it. Judge usefulness from that reader's
  point of view.
  - For human-facing instructions such as `README.md`, make each procedure
    usable on its own. State prerequisites, where to run the commands, and
    what they should accomplish. Repeat information where readers need it
    rather than assuming they read an earlier section.
  - For agent-facing reference files, keep facts and rules concise. Use
    precise references instead of repeating details when the reference
    preserves what the agent needs to find or decide.
  - In mixed-audience files, apply these rules by section. Distinguish
    accidental duplication from repetition that makes an instruction usable.

### Changes and validation

- Preserve existing behavior unless the user requests a behavior change.
- Reuse existing definitions when they represent the same concept. Do not
  duplicate constants or change their types merely for convenience.
- In production code and tests, do not substitute a raw literal for a named
  domain, protocol, file-format, or foreign-API value. Use a suitable symbolic
  representation. If none exists, design the appropriate abstraction first;
  propose it as a separate prerequisite when it is outside the current scope.
  A comment or test-local constant that merely labels a duplicated value is not
  a substitute. Ordinary numeric test data does not need a named constant.
- Apply the named-domain-value rule to values supplied implicitly by defaults
  or aggregate initialization, not just explicit assignments. Check every
  affected domain field, including type discriminants. Do not invent placeholder
  values for absent data merely to satisfy an implementation.
- Before proposing a solution, identify the capability needed, not just a
  mechanism that could provide it. Check the project, existing dependencies,
  and standard library for suitable abstractions; also investigate established
  domain-specific libraries when they may offer a better fit. Compare relevant
  alternatives for suitability, compatibility, complexity, and dependency cost.
  Explain why a custom or lower-level solution is preferable when proposing one.
- Before proposing code that depends on safety or compatibility assumptions,
  identify those assumptions and establish where each one is enforced in the
  actual calling path. Do not treat a documented precondition or a unit test as
  enforcement. If a required guarantee is not established, propose its
  prerequisite first rather than presenting the dependent code as ready to use.
- Before proposing a change, identify the concrete problem it solves or the
  capability it enables, and check whether the existing behavior already
  satisfies that need. Call a change a prerequisite only when it is required
  by an identified later step. If its benefit is speculative, investigate
  further instead of presenting it as necessary work.
- Before proposing or reviewing changes, recheck the current project files.
  Verify that snippets, paths, declarations, imports, call sites, and validation
  commands agree with the existing and proposed structure. Do not assume that
  previously inspected files are unchanged.
- When revising part of an earlier proposal, use the current files as the
  baseline and include any missing dependencies that are within scope. If a
  dependency requires work outside the requested scope, propose it as a
  separate, earlier work package instead of silently expanding the task.
- Do not overwrite or revert user changes.
- Do not commit, push, or create branches unless the user explicitly asks.
- Run focused tests or builds when available. State what was run and report
  failures accurately; do not claim validation passed unless it did.

When investigating the application's architecture or behavior, use the
relevant sections of `docs/game-technical-overview.md` and
`docs/repo-index.md` as starting points. When external research is relevant,
consult `docs/internet-index.md`. Recheck the source and callers needed for the
task, but do not repeat broader investigations unnecessarily. When an
investigation reveals useful, verified information that is missing or
outdated, propose the corresponding documentation update.
