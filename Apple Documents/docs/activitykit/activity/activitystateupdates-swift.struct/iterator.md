---
title: "Activity.ActivityStateUpdates.Iterator"
path: /documentation/activitykit/activity/activitystateupdates-swift.struct/iterator
url: https://developer.apple.com/documentation/activitykit/activity/activitystateupdates-swift.struct/iterator
kind: struct
module: ActivityKit
platforms: "iOS 16.1+, iPadOS 16.1+"
---

# Activity.ActivityStateUpdates.Iterator

*Structure*

An iterator for accessing individual data entries from the series.

**Availability:** iOS 16.1+, iPadOS 16.1+

```swift
struct Iterator
```

## Relationships

### Conforms To

- [`AsyncIteratorProtocol`](../../../swift/asynciteratorprotocol.md) — A type that asynchronously supplies the values of a sequence one at a time.
- [`Sendable`](../../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Creating an iterator

- [`makeAsyncIterator()`](makeasynciterator().md) — Creates the asynchronous iterator that produces results from this asynchronous sequence.
- [`Activity.ActivityStateUpdates.Element`](element.md) — The type of element this asynchronous sequence produces.
