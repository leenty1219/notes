---
title: "dequeueIfDataReady()"
path: /documentation/coremedia/cmbufferqueue/dequeueifdataready()
url: https://developer.apple.com/documentation/coremedia/cmbufferqueue/dequeueifdataready()
kind: method
module: Core Media
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# dequeueIfDataReady()

*Instance Method*

Dequeues a buffer from the queue, if it’s ready.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func dequeueIfDataReady() -> CMBuffer?
```

## Return Value

A buffer or `nil` if the buffer is empty or the data isn’t ready.

## See Also

### Managing a Queue

- [`enqueue(_:)`](enqueue(__)~79b204.md) — Enqueues a buffer to the queue.
- [`dequeue()`](dequeue().md) — Dequeues a buffer from the queue.
- [`markEndOfData()`](markendofdata().md) — Marks a buffer as being at the end of its data.
- [`reset()`](reset().md) — Empties the queue and resets its end-of-data state.
- [`reset(_:)`](reset(__)~4ecefc.md) — Resets a buffer with a callback block.
