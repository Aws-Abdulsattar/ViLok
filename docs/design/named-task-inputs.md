# Named task inputs and scalar defaults (proposal #119)

A task that takes two numbers is easy to call backwards. Naming the values
helps: `calculate using quantity as 3, price as 20`. A default lets a caller
omit a value deliberately. Neither form is active language syntax.

```text
set one to calculate using price as 20
set three to calculate using quantity as 3, price as 20
set legacy to calculate using 20, 3

task calculate using price as number, quantity as number default 1
    give back price * quantity
end task
```

The proposed results are 20, 60 and 60. Today's public interpreter does **not**
accept this declaration. See the [existing task design](program-structure.md);
the current source parser separates parameters and positional inputs with
commas rather than the older sketch's `and`.

## One spelling per form

```text
scalar-parameter = name "as" ("text" | "number" | "boolean") ["default" literal]
parameter-list   = scalar-parameter ("," scalar-parameter)*
call             = task-name ["using" (positional-list | named-list)]
positional-list  = expression ("," expression)*
named-list       = named ("," named)*
named            = parameter-name "as" expression
literal          = quoted-text | exact-number | "yes" | "no"
```

Here `default` is contextual immediately after the kind, not a new globally
reserved name. Headers retain the current task-name, identifier, private-scope
and duplicate checks. Required inputs precede optional inputs. Every default
must be a literal of its declared kind, even if no caller ever uses it.
No conversions, names, expressions or task calls in defaults. Numeric tokens
use the existing exact decimal parser. A text literal has straight double
quotes, no internal quotes or control characters, and may contain a comma.
Commas only separate expressions at the outer token level, as today.

Existing positional calls map left to right; only trailing optional inputs
may be omitted. Named calls can omit *any* optional input, in any order.
Reject a duplicate or unknown label, mixed styles, missing required inputs,
extra positional inputs and wrong kinds before executing the task. No supplied
inputs means omit `using`. No overloads, changes to recursion rules, new side
effects, or changes to existing list-valued positional calls. This proposal
only specifies defaults and labels for scalar signatures.

## What the prototype does

The [check-time binder](../../src/named_task_prototype.rs) takes validated
parameter names, raw default tokens, and the labels and inferred kinds of
caller expressions. It produces a new slot vector in parameter order without
reading caller locals or invoking any code. A supplied slot is an index into
the original call, not an expression to evaluate. During a future integration
evaluate each supplied expression **once in written order** in the caller,
then fill a fresh task frame by index or default. Preserve the existing return,
work, frame and error paths. An invalid plan never enters a frame, and no
state from a previous plan is reused.

Host-selected limits cap supplied and declared inputs (also at most the
current 32), label bytes (also at most 64) and bytes per default token.
The immutable signature is checked once; each bind uses O(p) auxiliary space
and at most O(p²) bounded name comparisons for p parameters. No global
registry, system access or dependencies. The binder doesn't implement the
public parser or execute proposed syntax. Its [Cargo tests](../../tests/named_task_prototype.rs)
also exercise the existing positional interpreter and its scope isolation.
