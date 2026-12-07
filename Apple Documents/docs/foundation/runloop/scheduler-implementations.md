---
title: "Scheduler Implementations"
path: /documentation/foundation/runloop/scheduler-implementations
url: https://developer.apple.com/documentation/foundation/runloop/scheduler-implementations
kind: collectionGroup
module: Foundation
---

# Scheduler Implementations

*API Collection*

## Topics

### Structures

- [`RunLoop.SchedulerOptions`](scheduleroptions.md) — A set of options that affect the operation of the run loop scheduler.
- [`RunLoop.SchedulerTimeType`](schedulertimetype.md) — The scheduler time type that the run loop uses.

### Instance Properties

- [`minimumTolerance`](minimumtolerance.md) — The minimum tolerance the run loop scheduler allows.
- [`now`](now.md) — The run loop scheduler’s definition of the current moment in time.

### Instance Methods

- [`schedule(after:interval:tolerance:options:_:)`](schedule(after_interval_tolerance_options___)~b2d94d.md) — Performs the action at some time after the specified date, at the specified frequency, using the specified tolerance and options.
- [`schedule(after:tolerance:options:_:)`](schedule(after_tolerance_options___)~2006c9.md) — Performs the action at some time after the specified date, using the specified tolerance and options.
- [`schedule(options:_:)`](schedule(options___)~147d8b.md) — Performs the action at some time after the specified date, using the scheduler’s minimum tolerance.
