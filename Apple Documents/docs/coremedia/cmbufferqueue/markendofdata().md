---
title: "markEndOfData()"
path: /documentation/coremedia/cmbufferqueue/markendofdata()
url: https://developer.apple.com/documentation/coremedia/cmbufferqueue/markendofdata()
kind: method
module: Core Media
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# markEndOfData()

*Instance Method*

Marks a buffer as being at the end of its data.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func markEndOfData() throws
```

## See Also

### Managing a Queue

- [`enqueue(_:)`](enqueue(__)~79b204.md) — Enqueues a buffer to the queue.
- [`dequeue()`](dequeue().md) — Dequeues a buffer from the queue.
- [`dequeueIfDataReady()`](dequeueifdataready().md) — Dequeues a buffer from the queue, if it’s ready.
- [`reset()`](reset().md) — Empties the queue and resets its end-of-data state.
- [`reset(_:)`](reset(__)~4ecefc.md) — Resets a buffer with a callback block.
