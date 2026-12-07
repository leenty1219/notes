---
title: "NotificationQueue.NotificationCoalescing"
path: /documentation/foundation/notificationqueue/notificationcoalescing
url: https://developer.apple.com/documentation/foundation/notificationqueue/notificationcoalescing
kind: struct
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NotificationQueue.NotificationCoalescing

*Structure*

The constants that specify how notifications are coalesced.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
struct NotificationCoalescing
```

## Overview

These constants are used by the [`enqueue(_:postingStyle:coalesceMask:forModes:)`](enqueue(__postingstyle_coalescemask_formodes_)~88b4c6.md) method.

## Topics

### Constants

- [`none`](notificationcoalescing/none.md) — Do not coalesce notifications in the queue.
- [`onName`](notificationcoalescing/onname.md) — Coalesce notifications with the same name.
- [`onSender`](notificationcoalescing/onsender.md) — Coalesce notifications with the same object.

### Initializers

- [`init(rawValue:)`](notificationcoalescing/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`ExpressibleByArrayLiteral`](../../swift/expressiblebyarrayliteral.md) — A type that can be initialized using an array literal.
- [`OptionSet`](../../swift/optionset.md) — A type that presents a mathematical set interface to a bit set.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`SetAlgebra`](../../swift/setalgebra.md) — A type that provides mathematical set operations.

## See Also

### Constants

- [`NotificationQueue.PostingStyle`](postingstyle.md) — The constants that specify when notifications are posted.
