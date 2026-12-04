---
title: "reset(_:)"
path: /documentation/coremedia/cmbufferqueue/reset(_:)
url: https://developer.apple.com/documentation/coremedia/cmbufferqueue/reset(_:)
kind: method
module: Core Media
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# reset(_:)

*Instance Method*

Resets a buffer with a callback block.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func reset(_ body: (CMBuffer) throws -> ()) throws
```

## Parameters

- `body`: 

## See Also

### Managing a Queue

- [`enqueue(_:)`](enqueue(__)~79b204.md) — Enqueues a buffer to the queue.
- [`dequeue()`](dequeue().md) — Dequeues a buffer from the queue.
- [`dequeueIfDataReady()`](dequeueifdataready().md) — Dequeues a buffer from the queue, if it’s ready.
- [`markEndOfData()`](markendofdata().md) — Marks a buffer as being at the end of its data.
- [`reset()`](reset().md) — Empties the queue and resets its end-of-data state.
