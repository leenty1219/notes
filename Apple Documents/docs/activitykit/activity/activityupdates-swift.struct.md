---
title: "Activity.ActivityUpdates"
path: /documentation/activitykit/activity/activityupdates-swift.struct
url: https://developer.apple.com/documentation/activitykit/activity/activityupdates-swift.struct
kind: struct
module: ActivityKit
platforms: "iOS 16.1+, iPadOS 16.1+"
---

# Activity.ActivityUpdates

*Structure*

A structure that offers functionality to observe changes to a Live Activity.

**Availability:** iOS 16.1+, iPadOS 16.1+

```swift
struct ActivityUpdates
```

## Topics

### Creating an iterator

- [`makeAsyncIterator()`](activityupdates-swift.struct/makeasynciterator().md) — Creates the asynchronous iterator that produces results from this asynchronous sequence.
- [`Activity.ActivityUpdates.Iterator`](activityupdates-swift.struct/iterator.md) — An iterator for accessing individual data entries from the series.
- [`Activity.ActivityUpdates.Element`](activityupdates-swift.struct/element.md) — The type of element this asynchronous sequence produces.

## Relationships

### Conforms To

- [`AsyncSequence`](../../swift/asyncsequence.md) — A type that provides asynchronous, sequential, iterated access to its elements.

## See Also

### Accessing Live Activities

- [`activities`](activities.md) — An array of your app’s current Live Activities.
- [`activityUpdates`](activityupdates-swift.type.property.md) — An asynchronous sequence you use to observe changes to ongoing Live Activities and to asynchronously access a Live Activity when you start it.
