
# Purpose
This file indexes reusable external references. For each entry, record the
topic, URL, what the source supports, and relevant version or date context.
Keep entries concise and distinguish external information from behavior
verified in this repository.

## Recap
When the user asks for a "recap", it is expected that the agent evaluate if there is new information that should be cached in this file. If there is, the new information must be presentes as cut-and-paste snippets for the user.
The snippets must come with line number for where to paste or replace, and snippets must be presented in descending order with respect to line number.

## Index

| Topic | Reference | Relevance |
|---|---|---|
| Partially initialized storage | [Rust `MaybeUninit`](https://doc.rust-lang.org/std/mem/union.MaybeUninit.html) | Initialization requirements, layout guarantees, and safety constraints. |
| Raw memory copying | [Rust `ptr::copy`](https://doc.rust-lang.org/std/ptr/fn.copy.html) | Overlapping copies, preservation of initialization state, and pointer requirements. |
| Shared-state tests | [`serial_test` 4.0.1: `serial`](https://docs.rs/serial_test/4.0.1/serial_test/attr.serial.html) | Serializes tests with matching keys; execution order is not guaranteed. |
| Standard channels | [Rust `std::sync::mpsc`](https://doc.rust-lang.org/std/sync/mpsc/) | Bounded and unbounded FIFO channels; multiple senders, one receiver; blocking and nonblocking operations. |
| Audio callbacks | SDL2_mixer: [`Mix_SetPostMix`](https://wiki.libsdl.org/SDL2_mixer/Mix_SetPostMix); SDL2: [`SDL_OpenAudioDevice`](https://wiki.libsdl.org/SDL2/SDL_OpenAudioDevice) | Post-mix runs inside an audio callback; SDL audio callbacks usually run on a separate thread. |
| Enum conversion | [`num-derive` 0.5.1: `FromPrimitive`](https://docs.rs/num-derive/0.5.1/num_derive/derive.FromPrimitive.html) | Derives numeric conversion for simple enums from their variants. |
| C-representation limitation | [`num_enum_derive` 0.7.6 parser](https://docs.rs/crate/num_enum_derive/0.7.6/source/src/parsing.rs) | Rejects `#[repr(C)]`; its primitive conversion derive requires an integer representation. |
| Virtual joystick testing | SDL2: [`SDL_JoystickAttachVirtual`](https://wiki.libsdl.org/SDL2/SDL_JoystickAttachVirtual), [`SDL_JoystickSetVirtualAxis`](https://wiki.libsdl.org/SDL2/SDL_JoystickSetVirtualAxis), [`SDL_JoystickSetVirtualButton`](https://wiki.libsdl.org/SDL2/SDL_JoystickSetVirtualButton) | Available since SDL 2.0.14. Virtual axis and button changes take effect on the next joystick update. May support testing the producer without hardware. |
| ECS | [Bevy ECS 0.20.1](https://docs.rs/bevy_ecs/0.20.1/bevy_ecs/) | Example of entities, components, systems, scheduling and storage tradeoffs; not a selected dependency. |
| Game components | [Game Programming Patterns: Component](https://gameprogrammingpatterns.com/component.html) | Composition, domain separation, ordering and complexity tradeoffs. |
| Ports and adapters | [Cockburn: Hexagonal Architecture, 2005](https://alistair.cockburn.us/hexagonal-architecture/) | Purpose-oriented contracts and replaceable technology-specific adapters. |
| SDL audio driver selection | [SDL2 `SDL_HINT_AUDIODRIVER`](https://wiki.libsdl.org/SDL2/SDL_HINT_AUDIODRIVER) | `SDL_AUDIODRIVER` works as an environment variable before SDL 2.0.22; setting it as an SDL hint requires 2.0.22 or later. Select the driver before SDL initialization. |
| Test process environment | [Rust `std::env::set_var`](https://doc.rust-lang.org/std/env/fn.set_var.html#safety) | On multithreaded non-Windows programs, changing the process environment is generally unsound; use `Command::env` to configure a child process instead. |
| SDL keyboard symbols | SDL2: [`SDL_Keysym`](https://wiki.libsdl.org/SDL2/SDL_Keysym), [`SDL_Keycode`](https://wiki.libsdl.org/SDL2/SDL_Keycode) | `scancode` identifies a physical key; `sym` is a layout-dependent virtual key. For translated text, SDL points to `SDL_TEXTINPUT`. |
| Mouse acceleration arithmetic | [GCC x86 options: `-mfpmath`](https://gcc.gnu.org/onlinedocs/gcc/x86-Options.html#index-mfpmath); [Rust Reference: numeric casts](https://doc.rust-lang.org/reference/expressions/operator-expr.html#numeric-cast) | GCC defaults to SSE floating-point arithmetic on x86-64; x87 can retain excess precision. Rust specifies integer-to-float rounding and saturating, truncating float-to-integer casts. These references support source comparison, not verification of the project build. |
| Module file layout | [Rust Reference: module source filenames](https://doc.rust-lang.org/reference/items/modules.html#module-source-filenames); [Rust Book: alternate file paths](https://doc.rust-lang.org/book/ch07-05-separating-modules-into-different-files.html#alternate-file-paths) | The newer `foo.rs` plus `foo/` layout is encouraged; `foo/mod.rs` remains supported. Both need explicit child-module declarations. This project should avoid use of mod.rs|
