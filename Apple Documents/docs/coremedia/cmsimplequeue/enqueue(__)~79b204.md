---
title: "enqueue(_:)"
path: /documentation/coremedia/cmsimplequeue/enqueue(_:)
url: https://developer.apple.com/documentation/coremedia/cmsimplequeue/enqueue(_:)
kind: method
module: Core Media
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# enqueue(_:)

*Instance Method*

Enqueues an element in the queue.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func enqueue(_ element: UnsafeRawPointer) throws
```

## Parameters

- `element`: The element to enqueue.

## See Also

### Managing Queues

- [`dequeue()`](dequeue().md) — Dequeues an element from the queue.
- [`reset()`](reset().md) — Resets the queue.
