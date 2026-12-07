---
title: "NotificationCenter.Notifications.Iterator"
path: /documentation/foundation/notificationcenter/notifications/iterator
url: https://developer.apple.com/documentation/foundation/notificationcenter/notifications/iterator
kind: struct
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# NotificationCenter.Notifications.Iterator

*Structure*

The asynchronous iterator created by this asynchronous sequence.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
struct Iterator
```

## Topics

### Iterating over Elements

- [`next()`](iterator/next().md) — Asynchronously advances to the next element and returns it, or ends the sequence if there is no next element.

### Supporting Types

- [`NotificationCenter.Notifications.Element`](element.md) — The type of element produced by this asynchronous sequence.

## Relationships

### Conforms To

- [`AsyncIteratorProtocol`](../../../swift/asynciteratorprotocol.md) — A type that asynchronously supplies the values of a sequence one at a time.

## See Also

### Creating an Iterator

- [`makeAsyncIterator()`](makeasynciterator().md) — Creates the asynchronous iterator that produces elements of this asynchronous sequence.
