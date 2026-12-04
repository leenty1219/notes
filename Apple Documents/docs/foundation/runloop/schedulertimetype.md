---
title: "RunLoop.SchedulerTimeType"
path: /documentation/foundation/runloop/schedulertimetype
url: https://developer.apple.com/documentation/foundation/runloop/schedulertimetype
kind: struct
module: Foundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# RunLoop.SchedulerTimeType

*Structure*

The scheduler time type that the run loop uses.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
struct SchedulerTimeType
```

## Topics

### Creating Scheduler Times

- [`init(_:)`](schedulertimetype/init(__)~00a2b9.md) — Initializes a run loop scheduler time with the given date.

### Working with Scheduler Time Intervals

- [`RunLoop.SchedulerTimeType.Stride`](schedulertimetype/stride.md) — The interval by which run loop times advance.
- [`advanced(by:)`](schedulertimetype/advanced(by_)~eca6cf.md) — Returns a run loop scheduler time calculated by advancing this instance’s time by the given interval.
- [`distance(to:)`](schedulertimetype/distance(to_)~55ea9d.md) — Returns the distance to another run loop scheduler time.

### Inspecting Properties

- [`date`](schedulertimetype/date.md) — The date this type represents.

## Relationships

### Conforms To

- [`Comparable`](../../swift/comparable.md) — A type that can be compared using the relational operators `<`, `<=`, `>=`, and `>`.
- [`Decodable`](../../swift/decodable.md) — A type that can decode itself from an external representation.
- [`Encodable`](../../swift/encodable.md) — A type that can encode itself to an external representation.
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`Strideable`](../../swift/strideable.md) — A type representing continuous, one-dimensional values that can be offset and measured.

## See Also

### Scheduling Combine Publishers

- [`schedule(options:_:)`](schedule(options___)~147d8b.md) — Performs the action at some time after the specified date, using the scheduler’s minimum tolerance.
- [`schedule(after:tolerance:options:_:)`](schedule(after_tolerance_options___)~2006c9.md) — Performs the action at some time after the specified date, using the specified tolerance and options.
- [`schedule(after:interval:tolerance:options:_:)`](schedule(after_interval_tolerance_options___)~b2d94d.md) — Performs the action at some time after the specified date, at the specified frequency, using the specified tolerance and options.
- [`minimumTolerance`](minimumtolerance.md) — The minimum tolerance the run loop scheduler allows.
- [`now`](now.md) — The run loop scheduler’s definition of the current moment in time.
- [`RunLoop.SchedulerOptions`](scheduleroptions.md) — A set of options that affect the operation of the run loop scheduler.
