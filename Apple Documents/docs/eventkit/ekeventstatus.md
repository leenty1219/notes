---
title: "EKEventStatus"
path: /documentation/eventkit/ekeventstatus
url: https://developer.apple.com/documentation/eventkit/ekeventstatus
kind: enum
module: EventKit
platforms: "iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS"
---

# EKEventStatus

*Enumeration*

The event’s status.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS

```swift
enum EKEventStatus
```

## Topics

### Constants

- [`EKEventStatus.none`](ekeventstatus/none.md) — The event has no status.
- [`EKEventStatus.confirmed`](ekeventstatus/confirmed.md) — The event is confirmed.
- [`EKEventStatus.tentative`](ekeventstatus/tentative.md) — The event is tentative.
- [`EKEventStatus.canceled`](ekeventstatus/canceled.md) — The event is canceled.

### Initializers

- [`init(rawValue:)`](ekeventstatus/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Scheduling Events

- [`EKEventAvailability`](ekeventavailability.md) — The event’s availability setting for scheduling purposes.
