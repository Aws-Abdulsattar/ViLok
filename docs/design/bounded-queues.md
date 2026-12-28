# Bounded queues (proposal for #130)

A print list might need the oldest request first. An urgent request might
need to go ahead of ordinary requests. These queues only store local data.
They never print, run a task, start a thread or access a device.

## Proposed wording

Each line below is one statement. Angle brackets mark placeholders.
These forms remain candidate-only and need explicit maintainer approval before becoming the default grammar. They run in the shared interpreter only with the opt-in Cargo feature `candidate-queues`.

```text
set <name> to an empty queue of <kind>
set <name> to an empty priority queue of <kind>
enqueue <value> into <name>
enqueue <value> into <name> with priority <number>
set <target> to dequeue from <name>
```

Use a fresh queue name and choose exactly one kind: `text`, `number` or
`boolean`. A value is a scalar literal or scalar variable of that kind.
A priority is a number literal or numeric variable. Use a fresh scalar
target for removal. Validate the target before removing anything.
Queue names cannot be copied, nested or used as scalar targets.

```vilok
set pending to an empty queue of text
enqueue "first" into pending
enqueue "second" into pending
set next to dequeue from pending

set jobs to an empty priority queue of text
enqueue "draft" into jobs with priority 1
enqueue "proof" into jobs with priority 3
enqueue "cover" into jobs with priority 3
set urgent to dequeue from jobs
```

With enough space, next holds "first" and urgent holds "proof".
The remaining jobs come out as "cover", then "draft".

## Ordering and limits

- FIFO accepts only the short enqueue form and removes the oldest item.
- Priority queues require the priority clause. Higher numbers leave first.
  Exact decimal comparison allows negative and fractional priorities.
  Equal priorities keep arrival order. Only the value is returned.
- Like [lists](../decisions.md), queues allow duplicates and hold one
  scalar kind. The declared kind survives removal of the last item.
  Lists support one-based access and replacement. Queues expose neither.
- The host sets each queue's maximum item count and total live UTF-8 text
  bytes. Zero slots is valid and rejects every insert. A full queue never
  evicts an item. Removal frees the slot and its text allowance.
- Check mode, kind, available slot, text budget and allocation in that
  order. Any failure leaves order, contents and allowances unchanged.
  Empty removal reports an error and must leave the target untouched.

## Prototype boundaries

The [prototype](../../src/queue_prototype.rs) takes evaluated, owned
values. It uses ViLok's Decimal for numbers and priorities. A deque
supports amortized constant-time FIFO insertion and constant-time removal.
Priority insertion finds the end of the equal-priority group by binary
search and may move O(n) entries. This avoids a tie counter that could wrap.
Repeated high priorities can delay lower priorities indefinitely.

The source preview reuses this storage and the ordinary list run ledger. Each retained entry carries one live-element reservation plus its UTF-8 text bytes; the reservation follows priority order and releases on dequeue, failed insertion or drop. FIFO enqueue/dequeue charge visits plus copied text; priority insertion also charges the current length before moving items. These shared cumulative work charges are not refunded. Per-queue item and text limits and aggregate run limits stop the run; an empty dequeue is a catchable data failure. The target is checked and its variable storage reserved before removal. These are logical limits, not a bound on allocator overhead. No host capability is added.

Run the examples and boundary tests with `cargo test --locked --test queue_prototype`.

## Run the candidate preview

```text
cargo run --locked --features candidate-queues -- check docs/design/queue-preview.vilok
cargo run --locked --features candidate-queues -- run docs/design/queue-preview.vilok
```

The [source example](queue-preview.vilok) prints `first`, `second`, `proof`, `cover`, `draft`, then `empty`. Native CLI and playground use the same engine. Default builds reject the new forms, and no script can activate the build feature.

Queue source work reuses the original completed design and prototype contributed in #130. This preview does not reopen or claim the contributor's issue, and does not imply that the wording is official.
