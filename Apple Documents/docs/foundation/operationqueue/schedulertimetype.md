---
title: "OperationQueue.SchedulerTimeType"
path: /documentation/foundation/operationqueue/schedulertimetype
url: https://developer.apple.com/documentation/foundation/operationqueue/schedulertimetype
kind: struct
module: Foundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# OperationQueue.SchedulerTimeType

*Structure*

The scheduler time type the operation queue uses.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
struct SchedulerTimeType
```

## Topics

### Creating Scheduler Time Types

- [`init(_:)`](schedulertimetype/init(__)~00a2b9.md) — Creates an operation queue scheduler time with the given date.

### Managing Scheduler Time Type Properties

- [`date`](schedulertimetype/date.md) — The date this type represents.
- [`advanced(by:)`](schedulertimetype/advanced(by_)~eca6cf.md) — Calculates an operation queue scheduler time by advancing the scheduler time type’s date by the given interval.
- [`distance(to:)`](schedulertimetype/distance(to_)~55ea9d.md) — The distance to another operation queue scheduler time.
- [`OperationQueue.SchedulerTimeType.Stride`](schedulertimetype/stride.md) — The interval by which operation queue times advance.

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

### Scheduling Operations

- [`schedule(after:tolerance:options:_:)`](schedule(after_tolerance_options___)~2006c9.md) — Performs the action at some time after the specified date, optionally taking into account tolerance if possible.
- [`schedule(after:interval:tolerance:options:_:)`](schedule(after_interval_tolerance_options___)~b2d94d.md) — Performs the action at some time after the specified date, at the specified frequency, optionally taking into account tolerance if possible.
- [`schedule(options:_:)`](schedule(options___)~147d8b.md) — Performs the action at the next possible opportunity.
- [`now`](now.md) — The operation queue’s definition of the current moment in time.
- [`minimumTolerance`](minimumtolerance.md) — The minimum tolerance the dispatch queue scheduler allows.
- [`OperationQueue.SchedulerOptions`](scheduleroptions.md) — A type that defines options the operation queue accepts.
