---
title: "makeAsyncIterator()"
path: /documentation/activitykit/activity/activitystateupdates-swift.struct/makeasynciterator()
url: https://developer.apple.com/documentation/activitykit/activity/activitystateupdates-swift.struct/makeasynciterator()
kind: method
module: ActivityKit
platforms: "iOS 16.1+, iPadOS 16.1+"
---

# makeAsyncIterator()

*Instance Method*

Creates the asynchronous iterator that produces results from this asynchronous sequence.

**Availability:** iOS 16.1+, iPadOS 16.1+

```swift
func makeAsyncIterator() -> Activity<Attributes>.ActivityStateUpdates.Iterator
```

## See Also

### Creating an iterator

- [`Activity.ActivityStateUpdates.Iterator`](iterator.md) — An iterator for accessing individual data entries from the series.
- [`Activity.ActivityStateUpdates.Element`](element.md) — The type of element this asynchronous sequence produces.
