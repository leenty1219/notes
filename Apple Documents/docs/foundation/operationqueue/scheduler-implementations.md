---
title: "Scheduler Implementations"
path: /documentation/foundation/operationqueue/scheduler-implementations
url: https://developer.apple.com/documentation/foundation/operationqueue/scheduler-implementations
kind: collectionGroup
module: Foundation
---

# Scheduler Implementations

*API Collection*

## Topics

### Structures

- [`OperationQueue.SchedulerOptions`](scheduleroptions.md) — A type that defines options the operation queue accepts.
- [`OperationQueue.SchedulerTimeType`](schedulertimetype.md) — The scheduler time type the operation queue uses.

### Instance Properties

- [`minimumTolerance`](minimumtolerance.md) — The minimum tolerance the dispatch queue scheduler allows.
- [`now`](now.md) — The operation queue’s definition of the current moment in time.

### Instance Methods

- [`schedule(after:interval:tolerance:options:_:)`](schedule(after_interval_tolerance_options___)~b2d94d.md) — Performs the action at some time after the specified date, at the specified frequency, optionally taking into account tolerance if possible.
- [`schedule(after:tolerance:options:_:)`](schedule(after_tolerance_options___)~2006c9.md) — Performs the action at some time after the specified date, optionally taking into account tolerance if possible.
- [`schedule(options:_:)`](schedule(options___)~147d8b.md) — Performs the action at the next possible opportunity.
