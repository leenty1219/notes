---
title: "CMSimpleQueueEnqueue(_:element:)"
path: /documentation/coremedia/cmsimplequeueenqueue(_:element:)
url: https://developer.apple.com/documentation/coremedia/cmsimplequeueenqueue(_:element:)
kind: func
module: Core Media
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMSimpleQueueEnqueue(_:element:)

*Function*

Enqueues an element in the queue.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
func CMSimpleQueueEnqueue(_ queue: CMSimpleQueue, element: UnsafeRawPointer) -> OSStatus
```

## Parameters

- `queue`: The queue on which to enqueue the element. Must not be `NULL`.
- `element`: Element to enqueue. Must not be `NULL` (`CMSimpleQueueDequeue` returns `NULL` to indicate an empty queue).

## Return Value

Returns `noErr` if the call succeeds or `kCMSimpleQueueError_QueueIsFull` if the queue is full.

## Discussion

If the queue is full, this operation fails.

## See Also

### Managing Queues

- [`CMSimpleQueueDequeue(_:)`](cmsimplequeuedequeue(__)~c8f01a.md) — Dequeues an element from the queue.
- [`CMSimpleQueueReset(_:)`](cmsimplequeuereset(__)~7a0186.md) — Resets the queue.
