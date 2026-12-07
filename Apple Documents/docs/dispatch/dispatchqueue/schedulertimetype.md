---
title: "DispatchQueue.SchedulerTimeType"
path: /documentation/dispatch/dispatchqueue/schedulertimetype
url: https://developer.apple.com/documentation/dispatch/dispatchqueue/schedulertimetype
kind: struct
module: Dispatch
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS, watchOS 6.0+"
---

# DispatchQueue.SchedulerTimeType

*Structure*

The scheduler time type used by the dispatch queue.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS, watchOS 6.0+

```swift
struct SchedulerTimeType
```

## Topics

### Creating Scheduler Times

- [`init(_:)`](schedulertimetype/init(__)~00a2b9.md) — Creates a dispatch queue time type instance.

### Working with Scheduler Time Intervals

- [`advanced(by:)`](schedulertimetype/advanced(by_)~eca6cf.md)
- [`distance(to:)`](schedulertimetype/distance(to_)~55ea9d.md)

### Inspecting Scheduler Time Properties

- [`dispatchTime`](schedulertimetype/dispatchtime.md) — The dispatch time represented by this type.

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

- [`DispatchQueue.SchedulerOptions`](scheduleroptions.md) — A set of options that affect the operation of the dispatch queue scheduler.
