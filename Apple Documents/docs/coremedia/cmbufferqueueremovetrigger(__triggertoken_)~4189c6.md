---
title: "CMBufferQueueRemoveTrigger(_:triggerToken:)"
path: /documentation/coremedia/cmbufferqueueremovetrigger(_:triggertoken:)
url: https://developer.apple.com/documentation/coremedia/cmbufferqueueremovetrigger(_:triggertoken:)
kind: func
module: Core Media
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMBufferQueueRemoveTrigger(_:triggerToken:)

*Function*

Removes a previously installed trigger from a buffer queue.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
func CMBufferQueueRemoveTrigger(_ queue: CMBufferQueue, triggerToken: CMBufferQueueTriggerToken) -> OSStatus
```

## Parameters

- `queue`: `CMBufferQueue` from which the trigger is to be removed.
- `triggerToken`: Trigger to remove from the queue.

## Return Value

A result code. See `Result Codes`

## Discussion

Triggers will automatically be removed when a queue is finalized.  However, if more than one module has access to a queue, it may be hard for an individual module to know when the queue is finalized since other modules may retain it.  To address this concern, modules should remove their triggers before they themselves are finalized.

## See Also

### Managing a Queue

- [`CMBufferQueueEnqueue(_:buffer:)`](cmbufferqueueenqueue(__buffer_)~8aede3.md) — Enqueues a buffer onto a queue.
- [`CMBufferQueueCallForEachBuffer(_:callback:refcon:)`](cmbufferqueuecallforeachbuffer(__callback_refcon_)~acd0ab.md) — Calls a function for every buffer in a queue.
- [`CMBufferQueueDequeue(_:)`](cmbufferqueuedequeue(__)~e45e3c.md) — Dequeues a buffer from a queue.
- [`CMBufferQueueDequeueIfDataReady(_:)`](cmbufferqueuedequeueifdataready(__)~718535.md) — Dequeues a buffer from a queue, if it’s ready.
- [`CMBufferQueueMarkEndOfData(_:)`](cmbufferqueuemarkendofdata(__)~759484.md) — Sets a marker to indicate this queue doesn’t allow enqueuing new buffers.
- [`CMBufferQueueReset(_:)`](cmbufferqueuereset(__)~4f5bfc.md) — Resets a buffer queue, which allows it to enqueue new buffers.
- [`CMBufferQueueResetWithCallback(_:callback:refcon:)`](cmbufferqueueresetwithcallback(__callback_refcon_)~f4b3e7.md) — A callback that invokes a function for every buffer in a queue and then resets the queue.
