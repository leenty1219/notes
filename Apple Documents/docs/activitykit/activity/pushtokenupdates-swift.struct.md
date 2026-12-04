---
title: "Activity.PushTokenUpdates"
path: /documentation/activitykit/activity/pushtokenupdates-swift.struct
url: https://developer.apple.com/documentation/activitykit/activity/pushtokenupdates-swift.struct
kind: struct
module: ActivityKit
platforms: "iOS 16.1+, iPadOS 16.1+"
---

# Activity.PushTokenUpdates

*Structure*

A structure that offers functionality to observe changes to the push token of a Live Activity.

**Availability:** iOS 16.1+, iPadOS 16.1+

```swift
struct PushTokenUpdates
```

## Topics

### Creating an iterator

- [`makeAsyncIterator()`](pushtokenupdates-swift.struct/makeasynciterator().md) — Creates the asynchronous iterator that produces results from this asynchronous sequence.
- [`Activity.PushTokenUpdates.Iterator`](pushtokenupdates-swift.struct/iterator.md) — An iterator for accessing individual data entries from the series.
- [`Activity.PushTokenUpdates.Element`](pushtokenupdates-swift.struct/element.md) — The type of element this asynchronous sequence produces.

## Relationships

### Conforms To

- [`AsyncSequence`](../../swift/asyncsequence.md) — A type that provides asynchronous, sequential, iterated access to its elements.

## See Also

### Using ActivityKit push notifications

- [`pushToken`](pushtoken.md) — The token you use to send ActivityKit push notifications to a Live Activity.
- [`pushTokenUpdates`](pushtokenupdates-swift.property.md) — An asynchronous sequence you use to observe changes to the push token of a Live Activity.
- [`pushToStartToken`](pushtostarttoken.md) — The token you use to start a Live Activity with an ActivityKit push notification.
- [`pushToStartTokenUpdates`](pushtostarttokenupdates.md) — An asynchronous sequence you use to observe changes to the token for starting a Live Activity with an ActivityKit push notification.
