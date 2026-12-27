# Typed task results (proposal #123)

A validation task can succeed with an exact price or explain why an input is not a price. That second outcome is normal data, not a thrown exception. A missing optional (#82) carries no explanation; neither a missing optional nor an empty string is silently converted into a failure.

## Candidate grammar, not available in shipped ViLok

One proposed spelling for each operation; the result-producing task declaration and caller are illustrated below. The existing task-call expression is reused rather than introducing a second call syntax.

```text
task validate_amount using amount as number returning result of number
    if amount is less than 0
        give back failure "negative amount"
    otherwise
        give back success amount
    end if
end task

set outcome to validate_amount using -1
if outcome succeeded
    show value of outcome
otherwise
    show reason of outcome
end if
```

```text
declaration := "task" NAME "using" NAME "as" KIND "returning result of" KIND
               NEWLINE body NEWLINE "end task"
return      := "give back success" expr | "give back failure" text_expr
binding     := "set" NAME "to" NAME "using" expr
inspection  := "if" NAME "succeeded" NEWLINE
               "show value of" NAME NEWLINE "otherwise" NEWLINE
               "show reason of" NAME NEWLINE "end if"
KIND        := "number" | "decimal" | "text"
```

Spaces between quoted words are significant; indentation above is illustrative. NAME and expr reuse existing name and expression rules. In this prototype each inspection's three names must designate the same binding. The declared kind is the success payload; every failure carries text even when a task declares a number. Return payloads are not coerced. The candidate contract requires every task exit to produce one of those two returns. The task check traverses both sides of every reachable branch, rejecting a missing return or a success of the wrong kind before the caller runs. Its leaves stand for already-evaluated scalar expressions; parsing this wording and resolving names are future work.

## Caller check and execution

- Every reachable path from binding to scope exit must inspect the result exactly once. An ordinary conditional does not discharge that obligation: inspecting on just one side is invalid. After a two-way join, checking only one predecessor is insufficient. A missing failure arm is invalid even if the task happens to succeed on this run.
- Access to a value in the failure arm, or a reason in the success arm, is rejected before either arm runs. Plain display, implicit truth tests, overwrite/discard, nested results, result collections and cyclic caller graphs are outside this grammar. Only the exhaustive inspection consumes the binding.
- The test-only IR represents a single **already-resolved** binding. Its forward-only conditional and join nodes model caller branches. A linear iterative pass tracks pending/handled states from every predecessor; one scan uses O(nodes) time and memory with a host-selected node cap. There is no recursive graph traversal. At runtime only one edge of an ordinary conditional and one arm of the inspection are selected.
- Success retains the existing task core's number, decimal or text value. The prototype models the arm's one display as a value slot, replacing that slot only on successful completion. This is not a transaction for the entire interpreter or for external effects.
- The host sets the node, execution-step and carried-text byte limits. Consuming the last available step is allowed. Exceeding a limit, or a host cancelling the task, stops execution **outside** the result. No catch, exception class, filesystem or network operation is introduced. Existing structured-failure classifications are not converted into validation strings.
- No parser, engine, approved guide or public ABI change. A checked task and its caller share one step allowance. This harness does not implement expression evaluation, source diagnostics, loop analysis or nested bindings. It intentionally checks already-built values, not their construction cost. Any future integration must share the engine's host budgets rather than giving each call a fresh allowance.

Run the isolated harness with `cargo test --locked --test task_result_prototype`.
