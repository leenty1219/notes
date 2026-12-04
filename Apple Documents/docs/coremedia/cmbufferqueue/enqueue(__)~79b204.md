---
title: "enqueue(_:)"
path: /documentation/coremedia/cmbufferqueue/enqueue(_:)
url: https://developer.apple.com/documentation/coremedia/cmbufferqueue/enqueue(_:)
kind: method
module: Core Media
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# enqueue(_:)

*Instance Method*

Enqueues a buffer to the queue.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func enqueue(_ buffer: CMBuffer) throws
```

## Parameters

- `buffer`: The buffer to enqueue.

## See Also

### Managing a Queue

- [`dequeue()`](dequeue().md) — Dequeues a buffer from the queue.
- [`dequeueIfDataReady()`](dequeueifdataready().md) — Dequeues a buffer from the queue, if it’s ready.
- [`markEndOfData()`](markendofdata().md) — Marks a buffer as being at the end of its data.
- [`reset()`](reset().md) — Empties the queue and resets its end-of-data state.
- [`reset(_:)`](reset(__)~4ecefc.md) — Resets a buffer with a callback block.
