---
title: "schedule(after:interval:tolerance:options:_:)"
path: /documentation/foundation/operationqueue/schedule(after:interval:tolerance:options:_:)
url: https://developer.apple.com/documentation/foundation/operationqueue/schedule(after:interval:tolerance:options:_:)
kind: method
module: Foundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# schedule(after:interval:tolerance:options:_:)

*Instance Method*

Performs the action at some time after the specified date, at the specified frequency, optionally taking into account tolerance if possible.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func schedule(after date: OperationQueue.SchedulerTimeType, interval: OperationQueue.SchedulerTimeType.Stride, tolerance: OperationQueue.SchedulerTimeType.Stride, options: OperationQueue.SchedulerOptions?, _ action: @escaping () -> Void) -> any Cancellable
```

## See Also

### Scheduling Operations

- [`schedule(after:tolerance:options:_:)`](schedule(after_tolerance_options___)~2006c9.md) — Performs the action at some time after the specified date, optionally taking into account tolerance if possible.
- [`schedule(options:_:)`](schedule(options___)~147d8b.md) — Performs the action at the next possible opportunity.
- [`now`](now.md) — The operation queue’s definition of the current moment in time.
- [`minimumTolerance`](minimumtolerance.md) — The minimum tolerance the dispatch queue scheduler allows.
- [`OperationQueue.SchedulerTimeType`](schedulertimetype.md) — The scheduler time type the operation queue uses.
- [`OperationQueue.SchedulerOptions`](scheduleroptions.md) — A type that defines options the operation queue accepts.
