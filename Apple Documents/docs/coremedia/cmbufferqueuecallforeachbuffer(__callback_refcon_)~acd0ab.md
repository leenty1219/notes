---
title: "CMBufferQueueCallForEachBuffer(_:callback:refcon:)"
path: /documentation/coremedia/cmbufferqueuecallforeachbuffer(_:callback:refcon:)
url: https://developer.apple.com/documentation/coremedia/cmbufferqueuecallforeachbuffer(_:callback:refcon:)
kind: func
module: Core Media
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMBufferQueueCallForEachBuffer(_:callback:refcon:)

*Function*

Calls a function for every buffer in a queue.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
func CMBufferQueueCallForEachBuffer(_ queue: CMBufferQueue, callback: (CMBuffer, UnsafeMutableRawPointer?) -> OSStatus, refcon: UnsafeMutableRawPointer?) -> OSStatus
```

## Parameters

- `queue`: `CMBufferQueue` that may contain multiple buffers.
- `callback`: Function to be called for each buffer. The callback may modify buffer attachments but should not modify sort-affecting properties (eg, timestamps). The callback should not make other calls to the buffer queue.
- `refcon`: Reference constant supplied to the callback function.

## Return Value

A result code. See [Sample Buffer Error Codes](sample-buffer-errors.md).

## Discussion

If the callback function returns an error, iteration will stop immediately and the error will be returned.

## See Also

### Managing a Queue

- [`CMBufferQueueEnqueue(_:buffer:)`](cmbufferqueueenqueue(__buffer_)~8aede3.md) — Enqueues a buffer onto a queue.
- [`CMBufferQueueDequeue(_:)`](cmbufferqueuedequeue(__)~e45e3c.md) — Dequeues a buffer from a queue.
- [`CMBufferQueueDequeueIfDataReady(_:)`](cmbufferqueuedequeueifdataready(__)~718535.md) — Dequeues a buffer from a queue, if it’s ready.
- [`CMBufferQueueMarkEndOfData(_:)`](cmbufferqueuemarkendofdata(__)~759484.md) — Sets a marker to indicate this queue doesn’t allow enqueuing new buffers.
- [`CMBufferQueueReset(_:)`](cmbufferqueuereset(__)~4f5bfc.md) — Resets a buffer queue, which allows it to enqueue new buffers.
- [`CMBufferQueueResetWithCallback(_:callback:refcon:)`](cmbufferqueueresetwithcallback(__callback_refcon_)~f4b3e7.md) — A callback that invokes a function for every buffer in a queue and then resets the queue.
- [`CMBufferQueueRemoveTrigger(_:triggerToken:)`](cmbufferqueueremovetrigger(__triggertoken_)~4189c6.md) — Removes a previously installed trigger from a buffer queue.
