---
title: "EKEventAvailability"
path: /documentation/eventkit/ekeventavailability
url: https://developer.apple.com/documentation/eventkit/ekeventavailability
kind: enum
module: EventKit
platforms: "iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS"
---

# EKEventAvailability

*Enumeration*

The event’s availability setting for scheduling purposes.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS

```swift
enum EKEventAvailability
```

## Topics

### Constants

- [`EKEventAvailability.notSupported`](ekeventavailability/notsupported.md) — Availability settings are not supported by the event’s calendar.
- [`EKEventAvailability.busy`](ekeventavailability/busy.md) — The event has a busy availability setting.
- [`EKEventAvailability.free`](ekeventavailability/free.md) — The event has a free availability setting.
- [`EKEventAvailability.tentative`](ekeventavailability/tentative.md) — The event has a tentative availability setting.
- [`EKEventAvailability.unavailable`](ekeventavailability/unavailable.md) — The event has an unavailable availability setting.

### Initializers

- [`init(rawValue:)`](ekeventavailability/init(rawvalue_)~856649.md)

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

- [`EKEventStatus`](ekeventstatus.md) — The event’s status.
