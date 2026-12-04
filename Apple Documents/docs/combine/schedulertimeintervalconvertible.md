---
title: "SchedulerTimeIntervalConvertible"
path: /documentation/combine/schedulertimeintervalconvertible
url: https://developer.apple.com/documentation/combine/schedulertimeintervalconvertible
kind: protocol
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# SchedulerTimeIntervalConvertible

*Protocol*

A protocol that provides a scheduler with an expression for relative time.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
protocol SchedulerTimeIntervalConvertible
```

## Topics

### Converting seconds to scheduler time intervals

- [`microseconds(_:)`](schedulertimeintervalconvertible/microseconds(__)~59fae7.md) — Converts the specified number of microseconds into an instance of this scheduler time type.
- [`milliseconds(_:)`](schedulertimeintervalconvertible/milliseconds(__)~16f23a.md) — Converts the specified number of milliseconds into an instance of this scheduler time type.
- [`nanoseconds(_:)`](schedulertimeintervalconvertible/nanoseconds(__)~8390c0.md) — Converts the specified number of nanoseconds into an instance of this scheduler time type.
- [`seconds(_:)`](schedulertimeintervalconvertible/seconds(__)-2cv8t~d2527a.md) — Converts the specified number of seconds, as a floating-point value, into an instance of this scheduler time type.
- [`seconds(_:)`](schedulertimeintervalconvertible/seconds(__)-3g8ay~458d23.md) — Converts the specified number of seconds into an instance of this scheduler time type.

## Relationships

### Conforming Types

- [`ImmediateScheduler.SchedulerTimeType.Stride`](immediatescheduler/schedulertimetype/stride.md) — The increment by which the immediate scheduler counts time.

## See Also

### Schedulers

- [`Scheduler`](scheduler.md) — A protocol that defines when and how to execute a closure.
- [`ImmediateScheduler`](immediatescheduler.md) — A scheduler for performing synchronous actions.
