---
title: "concurrent"
path: /documentation/dispatch/dispatchqueue/attributes/concurrent
url: https://developer.apple.com/documentation/dispatch/dispatchqueue/attributes/concurrent
kind: property
module: Dispatch
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# concurrent

*Type Property*

The queue schedules tasks concurrently.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
static let concurrent: DispatchQueue.Attributes
```

## Discussion

If this attribute is not present, the queue schedules tasks serially in first-in, first-out (FIFO) order.

## See Also

### Attributes

- [`initiallyInactive`](initiallyinactive.md) — The newly created queue is inactive.
