---
title: "NotificationQueue.PostingStyle"
path: /documentation/foundation/notificationqueue/postingstyle
url: https://developer.apple.com/documentation/foundation/notificationqueue/postingstyle
kind: enum
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NotificationQueue.PostingStyle

*Enumeration*

The constants that specify when notifications are posted.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
enum PostingStyle
```

## Overview

These constants are used by the [`enqueue(_:postingStyle:)`](enqueue(__postingstyle_)~c9a6a7.md) and [`enqueue(_:postingStyle:coalesceMask:forModes:)`](enqueue(__postingstyle_coalescemask_formodes_)~88b4c6.md) methods.

## Topics

### Constants

- [`NotificationQueue.PostingStyle.asap`](postingstyle/asap.md) — The notification is posted at the end of the current notification callout or timer.
- [`NotificationQueue.PostingStyle.whenIdle`](postingstyle/whenidle.md) — The notification is posted when the run loop is idle.
- [`NotificationQueue.PostingStyle.now`](postingstyle/now.md) — The notification is posted immediately after coalescing.

### Initializers

- [`init(rawValue:)`](postingstyle/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Constants

- [`NotificationQueue.NotificationCoalescing`](notificationcoalescing.md) — The constants that specify how notifications are coalesced.
