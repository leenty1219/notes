---
title: "Activity.ActivityStateUpdates"
path: /documentation/activitykit/activity/activitystateupdates-swift.struct
url: https://developer.apple.com/documentation/activitykit/activity/activitystateupdates-swift.struct
kind: struct
module: ActivityKit
platforms: "iOS 16.1+, iPadOS 16.1+"
---

# Activity.ActivityStateUpdates

*Structure*

A structure that offers functionality to observe state changes of a Live Activity.

**Availability:** iOS 16.1+, iPadOS 16.1+

```swift
struct ActivityStateUpdates
```

## Topics

### Creating an iterator

- [`makeAsyncIterator()`](activitystateupdates-swift.struct/makeasynciterator().md) — Creates the asynchronous iterator that produces results from this asynchronous sequence.
- [`Activity.ActivityStateUpdates.Iterator`](activitystateupdates-swift.struct/iterator.md) — An iterator for accessing individual data entries from the series.
- [`Activity.ActivityStateUpdates.Element`](activitystateupdates-swift.struct/element.md) — The type of element this asynchronous sequence produces.

## Relationships

### Conforms To

- [`AsyncSequence`](../../swift/asyncsequence.md) — A type that provides asynchronous, sequential, iterated access to its elements.

## See Also

### Observing the Live Activity life cycle

- [`activityState`](activitystate.md) — The current state of a Live Activity in its life cycle.
- [`ActivityState`](../activitystate.md) — The enum that describes the state of a Live Activity in its life cycle.
- [`activityStateUpdates`](activitystateupdates-swift.property.md) — An asynchronous sequence you use to observe activity state changes.
