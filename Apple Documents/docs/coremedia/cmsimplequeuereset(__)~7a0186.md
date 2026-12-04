---
title: "CMSimpleQueueReset(_:)"
path: /documentation/coremedia/cmsimplequeuereset(_:)
url: https://developer.apple.com/documentation/coremedia/cmsimplequeuereset(_:)
kind: func
module: Core Media
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMSimpleQueueReset(_:)

*Function*

Resets the queue.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
func CMSimpleQueueReset(_ queue: CMSimpleQueue) -> OSStatus
```

## Parameters

- `queue`: The queue to reset. Must not be `NULL`.

## Return Value

Returns `noErr` if the call succeeds.

## Discussion

This function resets the queue to an empty state. `CMSimpleQueueReset` isn’t synchronized in any way, so the client must hold off the reader thread and writer thread during this operation.

## See Also

### Managing Queues

- [`CMSimpleQueueEnqueue(_:element:)`](cmsimplequeueenqueue(__element_)~88eff8.md) — Enqueues an element in the queue.
- [`CMSimpleQueueDequeue(_:)`](cmsimplequeuedequeue(__)~c8f01a.md) — Dequeues an element from the queue.
