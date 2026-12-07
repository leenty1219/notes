---
title: "ImmediateScheduler.SchedulerTimeType"
path: /documentation/combine/immediatescheduler/schedulertimetype
url: https://developer.apple.com/documentation/combine/immediatescheduler/schedulertimetype
kind: struct
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# ImmediateScheduler.SchedulerTimeType

*Structure*

The time type used by the immediate scheduler.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
struct SchedulerTimeType
```

## Topics

### Declaring a scheduler timekeeping system

- [`ImmediateScheduler.SchedulerTimeType.Stride`](schedulertimetype/stride.md) — The increment by which the immediate scheduler counts time.

### Calculating time offsets

- [`advanced(by:)`](schedulertimetype/advanced(by_)~eca6cf.md) — Advances the time by the specified amount; this is meaningless in the context of an immediate scheduler.
- [`distance(to:)`](schedulertimetype/distance(to_)~55ea9d.md) — Returns the distance to another immediate scheduler time; this distance is always `0` in the context of an immediate scheduler.

## Relationships

### Conforms To

- [`Comparable`](../../swift/comparable.md) — A type that can be compared using the relational operators `<`, `<=`, `>=`, and `>`.
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Strideable`](../../swift/strideable.md) — A type representing continuous, one-dimensional values that can be offset and measured.

## See Also

### Declaring scheduler timekeeping and options

- [`ImmediateScheduler.SchedulerOptions`](scheduleroptions.md) — A type that defines options accepted by the immediate scheduler.
