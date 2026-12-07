---
title: "EKEntityMask"
path: /documentation/eventkit/ekentitymask
url: https://developer.apple.com/documentation/eventkit/ekentitymask
kind: struct
module: EventKit
platforms: "iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS"
---

# EKEntityMask

*Structure*

A bitmask of `EKEntityType` for specifying multiple entities at once.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS

```swift
struct EKEntityMask
```

## Topics

### Initializers

- [`init(rawValue:)`](ekentitymask/init(rawvalue_)~856649.md) — Creates an entity mask with the specified raw value.

### Constants

- [`event`](ekentitymask/event.md) — Represents an event.
- [`reminder`](ekentitymask/reminder.md) — Represents a reminder.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`ExpressibleByArrayLiteral`](../swift/expressiblebyarrayliteral.md) — A type that can be initialized using an array literal.
- [`OptionSet`](../swift/optionset.md) — A type that presents a mathematical set interface to a bit set.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`SetAlgebra`](../swift/setalgebra.md) — A type that provides mathematical set operations.
