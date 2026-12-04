---
title: "EKEventViewAction"
path: /documentation/eventkitui/ekeventviewaction
url: https://developer.apple.com/documentation/eventkitui/ekeventviewaction
kind: enum
module: EventKit UI
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.0+, visionOS 1.0+"
---

# EKEventViewAction

*Enumeration*

Describes the action taken to close the event view controller.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.0+, visionOS 1.0+

```swift
enum EKEventViewAction
```

## Topics

### Constants

- [`EKEventViewAction.done`](ekeventviewaction/done.md) — The user tapped the Done button.
- [`EKEventViewAction.responded`](ekeventviewaction/responded.md) — The user responded to and saved a pending event invitation.
- [`EKEventViewAction.deleted`](ekeventviewaction/deleted.md) — The user deleted the event.

### Initializers

- [`init(rawValue:)`](ekeventviewaction/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Responding to the Interface’s Dismissal

- [`eventViewController(_:didCompleteWith:)`](ekeventviewdelegate/eventviewcontroller(__didcompletewith_)~c3b6ae.md) — Invoked when closing the event view controller.
