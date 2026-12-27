# A window without a window

This Rust experiment tests the two examples in the [desktop apps proposal](desktop-apps.md) without opening a window. It is built by the Cargo test harness only. It adds no ViLok commands, runtime hooks or dependencies. Selecting a toolkit, integrating with the interpreter, or changing any language wording requires separate maintainer approval.

## What can change?

A window is an ordered list of up to 32 controls. Each has a small, unique ID and a nonblank, bounded label. Two buttons cannot have the same label. Bindings use IDs rather than displayed captions; construction rejects a missing ID or an action bound to an incompatible control. Text and numeric inputs are editable. Text and numeric outputs are read-only to events. Buttons bind to a fixed greeting, addition or subtraction action; there are no user-supplied callbacks.

Numeric inputs start at zero. Editing keeps the spelling and either an exact ViLok decimal or an invalid marker. A number box can therefore show the offending draft and **Enter a number** without changing a previously calculated result. An activation first checks enabled number boxes in declaration order. An invalid numeric operand is also rejected if its box is disabled. Disabling a box prevents edits but does not erase its value. An arithmetic or output-size error leaves the last result alone.

## Synthetic event traces

| Window | Events in order | What remains |
| --- | --- | --- |
| Greeter | Edit **Your name** to Maya; Tab; Enter | The button receives focus and the greeting becomes **Hello, Maya**. |
| Calculator | Edit **First** to 0.1; edit **Second** to 0.2; activate **Add** | Exact result **0.3**, not a binary floating-point approximation. |
| Same calculator | Edit **Second** to oops; activate **Subtract**; edit **Second** to 0.05; activate **Subtract** | The invalid press leaves **0.3** unchanged; the next succeeds with **0.05**. |

Dispatch runs one event to completion before the caller supplies the next one. There is no internal backlog, retry, timer or reentrant handler. Tab wraps in declaration order among enabled inputs and buttons, never among outputs. Enter activates only a focused button; Escape does nothing. A synthetic button press does not move focus. Disabling the focused control advances focus, or clears it if none remains. Close clears focus; inspecting final state is allowed, but every subsequent event is rejected.

## Limits and non-goals

The dispatch budget resets per event: one dispatch step, at most one step per control inspected, and four additional steps for a fixed button action. The ceiling is 40 steps; control lookup uses a fixed 256-slot ID table. An exhausted budget leaves the affected state untouched. Text edits, labels and generated text are separately limited to 512 UTF-8 bytes each. Size checks precede copying and greeting concatenation. Decimal parsing and checked arithmetic reuse the project's exact-decimal implementation. These are work bounds for this experiment, not timing guarantees or a general execution budget for future handlers.

Run `cargo test --locked --test window_prototype` for both example traces, validation, overflow, bounds, atomic updates, keyboard focus and closure. No renderer, OS events, screen-reader integration, layout, filesystem, network or shell access is part of this model. A real host would still need accessibility and lifecycle tests.
