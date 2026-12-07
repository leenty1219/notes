---
title: "CMBufferQueueEnqueue(_:buffer:)"
path: /documentation/coremedia/cmbufferqueueenqueue(_:buffer:)
url: https://developer.apple.com/documentation/coremedia/cmbufferqueueenqueue(_:buffer:)
kind: func
module: Core Media
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMBufferQueueEnqueue(_:buffer:)

*Function*

Enqueues a buffer onto a queue.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
func CMBufferQueueEnqueue(_ queue: CMBufferQueue, buffer buf: CMBuffer) -> OSStatus
```

## Parameters

- `queue`: The `CMBufferQueue` on which to enqueue the buffer.
- `buf`: The buffer to enqueue.

## Return Value

A result code. See `Result Codes`.

## Discussion

The buffer is retained by the queue, so the client can safely release the buffer if it has no further use for it. If the compare callback is non-`NULL`, this API performs an insertion sort using that compare operation. If the validation callback is non-`NULL`, this API calls it; if it returns a nonzero `OSStatus`, the buffer will not be enqueued and this API will return the same error `OSStatus`.

## See Also

### Managing a Queue

- [`CMBufferQueueCallForEachBuffer(_:callback:refcon:)`](cmbufferqueuecallforeachbuffer(__callback_refcon_)~acd0ab.md) — Calls a function for every buffer in a queue.
- [`CMBufferQueueDequeue(_:)`](cmbufferqueuedequeue(__)~e45e3c.md) — Dequeues a buffer from a queue.
- [`CMBufferQueueDequeueIfDataReady(_:)`](cmbufferqueuedequeueifdataready(__)~718535.md) — Dequeues a buffer from a queue, if it’s ready.
- [`CMBufferQueueMarkEndOfData(_:)`](cmbufferqueuemarkendofdata(__)~759484.md) — Sets a marker to indicate this queue doesn’t allow enqueuing new buffers.
- [`CMBufferQueueReset(_:)`](cmbufferqueuereset(__)~4f5bfc.md) — Resets a buffer queue, which allows it to enqueue new buffers.
- [`CMBufferQueueResetWithCallback(_:callback:refcon:)`](cmbufferqueueresetwithcallback(__callback_refcon_)~f4b3e7.md) — A callback that invokes a function for every buffer in a queue and then resets the queue.
- [`CMBufferQueueRemoveTrigger(_:triggerToken:)`](cmbufferqueueremovetrigger(__triggertoken_)~4189c6.md) — Removes a previously installed trigger from a buffer queue.
