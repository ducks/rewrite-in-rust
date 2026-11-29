# Concurrency without hidden lifecycle costs

## Choose from the workload

| Work | Starting point | Change when |
| --- | --- | --- |
| Small synchronous library operation | Ordinary function | The caller needs overlapping I/O |
| Finite independent CPU jobs | Scoped threads or Rayon | Task sizes and benchmarks justify parallelism |
| Many overlapping socket operations | Async API and an appropriate runtime | Existing runtime/target constraints require another choice |
| One stateful resource | One owner with bounded requests | Measurements or the contract require a different model |

Do not create a runtime per library call or start background threads in a
constructor without a documented shutdown contract. Let callers own runtime
and process lifecycle. If the library uses Tokio-specific I/O, say so instead
of claiming runtime independence. Keep CPU loops and blocking calls off async
executor threads; blocking tasks also need capacity and shutdown decisions.

## Example: bounded requests and observable overload

```rust
use std::sync::mpsc::{sync_channel, TrySendError};
let (sender, receiver) = sync_channel(1);
sender.try_send(10).unwrap();
assert!(matches!(sender.try_send(20), Err(TrySendError::Full(20))));
assert_eq!(receiver.recv().unwrap(), 10);
drop(receiver);
assert!(matches!(sender.try_send(30), Err(TrySendError::Disconnected(30))));
```

This example rejects overload. A blocking `send` would wait for capacity; an
unbounded channel would retain pending work in memory. Decide which behavior
the caller expects and whether a timeout can leave work already in flight.

## Example: scoped work that finishes before borrowed input disappears

```rust
let values = [1_u64, 2, 3, 4];
let total = std::thread::scope(|scope| {
    let (left, right) = values.split_at(2);
    let worker = scope.spawn(move || left.iter().sum::<u64>());
    let subtotal = right.iter().sum::<u64>();
    worker.join().expect("worker panic is a test failure") + subtotal
});
assert_eq!(total, 10);
```

This is a lifetime/lifecycle example, not a claim that four additions benefit
from threads. A public library needs a deliberate policy for worker panics.

## Async and shared-state decisions

Do not hold a synchronous mutex guard across `.await`. Keep a short critical
section that prepares owned work, release the lock, then await I/O. Async locks
can suspend waiters but still permit deadlocks and logical races. Prefer one
resource owner when that makes sequencing and recovery easier to express.

For every spawned task, record its owner, failure path, capacity limit and join
or abort behavior. Creating a future does not run it; dropping it may cancel
local progress without undoing external side effects. Avoid blind retries after
an ambiguous mutation. Design timeout/reconciliation semantics per operation.

Shutdown should stop intake, notify workers and wait for the chosen drain or
cancellation policy. A library should accept cancellation from its caller rather
than installing global signal handlers. Task abort and a dropped join handle
are not interchangeable lifecycle operations.

## Checks and sources

Test full and closed queues, failures, shutdown during work and ordering. Use
channels or controlled clocks instead of timing-sensitive sleeps. Rust's data
race protections do not prove application-level atomicity.

Sources: [bounded channels](https://doc.rust-lang.org/std/sync/mpsc/fn.sync_channel.html),
[Tokio shutdown](https://tokio.rs/tokio/topics/shutdown),
[Tokio shared state](https://tokio.rs/tokio/tutorial/shared-state).
