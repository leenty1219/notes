---
title: "OperationQueue.SchedulerOptions"
path: /documentation/foundation/operationqueue/scheduleroptions
url: https://developer.apple.com/documentation/foundation/operationqueue/scheduleroptions
kind: struct
module: Foundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# OperationQueue.SchedulerOptions

*Structure*

A type that defines options the operation queue accepts.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
struct SchedulerOptions
```

## Relationships

### Conforms To

- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Scheduling Operations

- [`schedule(after:tolerance:options:_:)`](schedule(after_tolerance_options___)~2006c9.md) — Performs the action at some time after the specified date, optionally taking into account tolerance if possible.
- [`schedule(after:interval:tolerance:options:_:)`](schedule(after_interval_tolerance_options___)~b2d94d.md) — Performs the action at some time after the specified date, at the specified frequency, optionally taking into account tolerance if possible.
- [`schedule(options:_:)`](schedule(options___)~147d8b.md) — Performs the action at the next possible opportunity.
- [`now`](now.md) — The operation queue’s definition of the current moment in time.
- [`minimumTolerance`](minimumtolerance.md) — The minimum tolerance the dispatch queue scheduler allows.
- [`OperationQueue.SchedulerTimeType`](schedulertimetype.md) — The scheduler time type the operation queue uses.
