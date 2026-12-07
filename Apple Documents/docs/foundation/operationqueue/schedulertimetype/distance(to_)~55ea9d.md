---
title: "distance(to:)"
path: /documentation/foundation/operationqueue/schedulertimetype/distance(to:)
url: https://developer.apple.com/documentation/foundation/operationqueue/schedulertimetype/distance(to:)
kind: method
module: Foundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# distance(to:)

*Instance Method*

The distance to another operation queue scheduler time.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func distance(to other: OperationQueue.SchedulerTimeType) -> OperationQueue.SchedulerTimeType.Stride
```

## Parameters

- `other`: Another operation queue scheduler time.

## Return Value

The time interval between this time and the other time.

## See Also

### Managing Scheduler Time Type Properties

- [`date`](date.md) — The date this type represents.
- [`advanced(by:)`](advanced(by_)~eca6cf.md) — Calculates an operation queue scheduler time by advancing the scheduler time type’s date by the given interval.
- [`OperationQueue.SchedulerTimeType.Stride`](stride.md) — The interval by which operation queue times advance.
