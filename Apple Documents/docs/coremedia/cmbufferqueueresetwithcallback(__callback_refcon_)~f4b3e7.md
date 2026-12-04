---
title: "CMBufferQueueResetWithCallback(_:callback:refcon:)"
path: /documentation/coremedia/cmbufferqueueresetwithcallback(_:callback:refcon:)
url: https://developer.apple.com/documentation/coremedia/cmbufferqueueresetwithcallback(_:callback:refcon:)
kind: func
module: Core Media
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMBufferQueueResetWithCallback(_:callback:refcon:)

*Function*

A callback that invokes a function for every buffer in a queue and then resets the queue.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
func CMBufferQueueResetWithCallback(_ queue: CMBufferQueue, callback: (CMBuffer, UnsafeMutableRawPointer?) -> Void, refcon: UnsafeMutableRawPointer?) -> OSStatus
```

## Parameters

- `queue`: `CMBufferQueue` being reset, that may contain multiple buffers.
- `callback`: Function to be called for each buffer.  The callback should not make other calls to the buffer queue.
- `refcon`: Reference constant to be passed to the callback function.

## Return Value

A result code. See `Result Codes`.

## See Also

### Managing a Queue

- [`CMBufferQueueEnqueue(_:buffer:)`](cmbufferqueueenqueue(__buffer_)~8aede3.md) — Enqueues a buffer onto a queue.
- [`CMBufferQueueCallForEachBuffer(_:callback:refcon:)`](cmbufferqueuecallforeachbuffer(__callback_refcon_)~acd0ab.md) — Calls a function for every buffer in a queue.
- [`CMBufferQueueDequeue(_:)`](cmbufferqueuedequeue(__)~e45e3c.md) — Dequeues a buffer from a queue.
- [`CMBufferQueueDequeueIfDataReady(_:)`](cmbufferqueuedequeueifdataready(__)~718535.md) — Dequeues a buffer from a queue, if it’s ready.
- [`CMBufferQueueMarkEndOfData(_:)`](cmbufferqueuemarkendofdata(__)~759484.md) — Sets a marker to indicate this queue doesn’t allow enqueuing new buffers.
- [`CMBufferQueueReset(_:)`](cmbufferqueuereset(__)~4f5bfc.md) — Resets a buffer queue, which allows it to enqueue new buffers.
- [`CMBufferQueueRemoveTrigger(_:triggerToken:)`](cmbufferqueueremovetrigger(__triggertoken_)~4189c6.md) — Removes a previously installed trigger from a buffer queue.
