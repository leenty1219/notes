---
title: "advanced(by:)"
path: /documentation/foundation/operationqueue/schedulertimetype/advanced(by:)
url: https://developer.apple.com/documentation/foundation/operationqueue/schedulertimetype/advanced(by:)
kind: method
module: Foundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# advanced(by:)

*Instance Method*

Calculates an operation queue scheduler time by advancing the scheduler time type’s date by the given interval.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func advanced(by n: OperationQueue.SchedulerTimeType.Stride) -> OperationQueue.SchedulerTimeType
```

## Parameters

- `n`: The time interval to advance [`date`](date.md) by.

## Return Value

An operation queue scheduler time advanced by the given interval from [`date`](date.md).

## See Also

### Managing Scheduler Time Type Properties

- [`date`](date.md) — The date this type represents.
- [`distance(to:)`](distance(to_)~55ea9d.md) — The distance to another operation queue scheduler time.
- [`OperationQueue.SchedulerTimeType.Stride`](stride.md) — The interval by which operation queue times advance.
