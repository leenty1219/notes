---
title: "dequeue()"
path: /documentation/coremedia/cmsimplequeue/dequeue()
url: https://developer.apple.com/documentation/coremedia/cmsimplequeue/dequeue()
kind: method
module: Core Media
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# dequeue()

*Instance Method*

Dequeues an element from the queue.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func dequeue() -> UnsafeRawPointer?
```

## Return Value

A pointer to a dequeued element.

## See Also

### Managing Queues

- [`enqueue(_:)`](enqueue(__)~79b204.md) — Enqueues an element in the queue.
- [`reset()`](reset().md) — Resets the queue.
