---
title: "dequeue()"
path: /documentation/coremedia/cmbufferqueue/dequeue()
url: https://developer.apple.com/documentation/coremedia/cmbufferqueue/dequeue()
kind: method
module: Core Media
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# dequeue()

*Instance Method*

Dequeues a buffer from the queue.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func dequeue() -> CMBuffer?
```

## Return Value

A buffer or `nil` if the buffer is empty.

## See Also

### Managing a Queue

- [`enqueue(_:)`](enqueue(__)~79b204.md) — Enqueues a buffer to the queue.
- [`dequeueIfDataReady()`](dequeueifdataready().md) — Dequeues a buffer from the queue, if it’s ready.
- [`markEndOfData()`](markendofdata().md) — Marks a buffer as being at the end of its data.
- [`reset()`](reset().md) — Empties the queue and resets its end-of-data state.
- [`reset(_:)`](reset(__)~4ecefc.md) — Resets a buffer with a callback block.
