---
title: "Activity.ContentUpdates"
path: /documentation/activitykit/activity/contentupdates-swift.struct
url: https://developer.apple.com/documentation/activitykit/activity/contentupdates-swift.struct
kind: struct
module: ActivityKit
platforms: "iOS 16.2+, iPadOS 16.2+"
---

# Activity.ContentUpdates

*Structure*

A structure that offers functionality to observe changes to the dynamic content of a Live Activity.

**Availability:** iOS 16.2+, iPadOS 16.2+

```swift
struct ContentUpdates
```

## Topics

### Structures

- [`Activity.ContentUpdates.Iterator`](contentupdates-swift.struct/iterator.md) — An iterator for accessing individual data entries from the series.

### Instance Methods

- [`makeAsyncIterator()`](contentupdates-swift.struct/makeasynciterator().md) — Creates the asynchronous iterator that produces results from this asynchronous sequence.

### Type Aliases

- [`Activity.ContentUpdates.Element`](contentupdates-swift.struct/element.md) — The type of element this asynchronous sequence produces.

## Relationships

### Conforms To

- [`AsyncSequence`](../../swift/asyncsequence.md) — A type that provides asynchronous, sequential, iterated access to its elements.

## See Also

### Observing Live Activity content changes

- [`contentUpdates`](contentupdates-swift.property.md) — An asynchronous sequence you use to observe changes to the dynamic content of a Live Activity.
