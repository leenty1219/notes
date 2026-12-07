---
title: "EKEventEditViewAction"
path: /documentation/eventkitui/ekeventeditviewaction
url: https://developer.apple.com/documentation/eventkitui/ekeventeditviewaction
kind: enum
module: EventKit UI
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.0+, visionOS 1.0+"
---

# EKEventEditViewAction

*Enumeration*

The action taken by the user after editing an event.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.0+, visionOS 1.0+

```swift
enum EKEventEditViewAction
```

## Topics

### Constants

- [`EKEventEditViewAction.canceled`](ekeventeditviewaction/canceled.md) — The user canceled changes made to the event.
- [`EKEventEditViewAction.saved`](ekeventeditviewaction/saved.md) — The user saved changes made to the event.
- [`EKEventEditViewAction.deleted`](ekeventeditviewaction/deleted.md) — The user deleted the event.
- [`cancelled`](ekeventeditviewaction/cancelled.md) — A static variable used to cancel changes made to the event.

### Initializers

- [`init(rawValue:)`](ekeventeditviewaction/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Finishing an Edit

- [`eventEditViewController(_:didCompleteWith:)`](ekeventeditviewdelegate/eventeditviewcontroller(__didcompletewith_)~6df989.md) — Invoked when the user finishes editing an event.
