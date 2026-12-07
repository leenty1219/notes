---
title: "CMBufferQueueMarkEndOfData(_:)"
path: /documentation/coremedia/cmbufferqueuemarkendofdata(_:)
url: https://developer.apple.com/documentation/coremedia/cmbufferqueuemarkendofdata(_:)
kind: func
module: Core Media
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMBufferQueueMarkEndOfData(_:)

*Function*

Sets a marker to indicate this queue doesn’t allow enqueuing new buffers.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
func CMBufferQueueMarkEndOfData(_ queue: CMBufferQueue) -> OSStatus
```

## Parameters

- `queue`: The `CMBufferQueue` being marked.

## Return Value

A result code. See `Result Codes`

## Discussion

All subsequent Enqueues will be rejected until [`CMBufferQueueReset(_:)`](cmbufferqueuereset(__)~4f5bfc.md) is called. Subsequent Dequeues will succeed as long as the queue is not empty.

## See Also

### Managing a Queue

- [`CMBufferQueueEnqueue(_:buffer:)`](cmbufferqueueenqueue(__buffer_)~8aede3.md) — Enqueues a buffer onto a queue.
- [`CMBufferQueueCallForEachBuffer(_:callback:refcon:)`](cmbufferqueuecallforeachbuffer(__callback_refcon_)~acd0ab.md) — Calls a function for every buffer in a queue.
- [`CMBufferQueueDequeue(_:)`](cmbufferqueuedequeue(__)~e45e3c.md) — Dequeues a buffer from a queue.
- [`CMBufferQueueDequeueIfDataReady(_:)`](cmbufferqueuedequeueifdataready(__)~718535.md) — Dequeues a buffer from a queue, if it’s ready.
- [`CMBufferQueueReset(_:)`](cmbufferqueuereset(__)~4f5bfc.md) — Resets a buffer queue, which allows it to enqueue new buffers.
- [`CMBufferQueueResetWithCallback(_:callback:refcon:)`](cmbufferqueueresetwithcallback(__callback_refcon_)~f4b3e7.md) — A callback that invokes a function for every buffer in a queue and then resets the queue.
- [`CMBufferQueueRemoveTrigger(_:triggerToken:)`](cmbufferqueueremovetrigger(__triggertoken_)~4189c6.md) — Removes a previously installed trigger from a buffer queue.
