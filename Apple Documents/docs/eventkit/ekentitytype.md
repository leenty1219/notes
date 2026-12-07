---
title: "EKEntityType"
path: /documentation/eventkit/ekentitytype
url: https://developer.apple.com/documentation/eventkit/ekentitytype
kind: enum
module: EventKit
platforms: "iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS"
---

# EKEntityType

*Enumeration*

The type of entities allowed for a source.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS

```swift
enum EKEntityType
```

## Topics

### Specifying Multiple Entities

- [`EKEntityMask`](ekentitymask.md) — A bitmask of `EKEntityType` for specifying multiple entities at once.

### Constants

- [`EKEntityType.event`](ekentitytype/event.md) — Represents an event.
- [`EKEntityType.reminder`](ekentitytype/reminder.md) — Represents a reminder.

### Initializers

- [`init(rawValue:)`](ekentitytype/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
