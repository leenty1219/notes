---
title: "EKSpan"
path: /documentation/eventkit/ekspan
url: https://developer.apple.com/documentation/eventkit/ekspan
kind: enum
module: EventKit
platforms: "iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS"
---

# EKSpan

*Enumeration*

An object that indicates whether modifications should apply to a single event or all future events of a recurring event.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS

```swift
enum EKSpan
```

## Topics

### Constants

- [`EKSpan.thisEvent`](ekspan/thisevent.md) — Modifications to this event instance should affect only this instance.
- [`EKSpan.futureEvents`](ekspan/futureevents.md) — Modifications to this event instance should also affect future instances of this event.

### Initializers

- [`init(rawValue:)`](ekspan/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Creating a Basic Recurrence Rule

- [`init(recurrenceWith:interval:end:)`](ekrecurrencerule/init(recurrencewith_interval_end_)~fb479d.md) — Initializes and returns a simple recurrence rule with a given frequency, interval, and end.
