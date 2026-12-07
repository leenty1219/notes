---
title: "CMSimpleQueueDequeue(_:)"
path: /documentation/coremedia/cmsimplequeuedequeue(_:)
url: https://developer.apple.com/documentation/coremedia/cmsimplequeuedequeue(_:)
kind: func
module: Core Media
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMSimpleQueueDequeue(_:)

*Function*

Dequeues an element from the queue.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
func CMSimpleQueueDequeue(_ queue: CMSimpleQueue) -> UnsafeRawPointer?
```

## Parameters

- `queue`: The queue from which to dequeue an element. Must not be `NULL`.

## Return Value

The dequeued element.  `NULL` if the queue was empty, or if there was some other error.

## See Also

### Managing Queues

- [`CMSimpleQueueEnqueue(_:element:)`](cmsimplequeueenqueue(__element_)~88eff8.md) — Enqueues an element in the queue.
- [`CMSimpleQueueReset(_:)`](cmsimplequeuereset(__)~7a0186.md) — Resets the queue.
