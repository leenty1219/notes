---
title: "makeAsyncIterator()"
path: /documentation/activitykit/activity/activityupdates-swift.struct/makeasynciterator()
url: https://developer.apple.com/documentation/activitykit/activity/activityupdates-swift.struct/makeasynciterator()
kind: method
module: ActivityKit
platforms: "iOS 16.1+, iPadOS 16.1+"
---

# makeAsyncIterator()

*Instance Method*

Creates the asynchronous iterator that produces results from this asynchronous sequence.

**Availability:** iOS 16.1+, iPadOS 16.1+

```swift
func makeAsyncIterator() -> Activity<Attributes>.ActivityUpdates.Iterator
```

## See Also

### Creating an iterator

- [`Activity.ActivityUpdates.Iterator`](iterator.md) — An iterator for accessing individual data entries from the series.
- [`Activity.ActivityUpdates.Element`](element.md) — The type of element this asynchronous sequence produces.
