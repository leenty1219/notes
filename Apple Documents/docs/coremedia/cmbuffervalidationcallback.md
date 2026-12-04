---
title: "CMBufferValidationCallback"
path: /documentation/coremedia/cmbuffervalidationcallback
url: https://developer.apple.com/documentation/coremedia/cmbuffervalidationcallback
kind: typealias
module: Core Media
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMBufferValidationCallback

*Type Alias*

A type alias for a callback that tests whether a buffer is in a valid state to add to a queue.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
typealias CMBufferValidationCallback = (CMBufferQueue, CMBuffer, UnsafeMutableRawPointer?) -> OSStatus
```

## Discussion

[`CMBufferQueueEnqueue(_:buffer:)`](cmbufferqueueenqueue(__buffer_)~8aede3.md) will call this function to validate buffers.

Return `noErr` if the buffer is in a valid state to add.

Return a nonzero error code if the buffer should be rejected; [`CMBufferQueueEnqueue(_:buffer:)`](cmbufferqueueenqueue(__buffer_)~8aede3.md) will return this error to the caller. If you do not have a more descriptive error code, use `kCMBufferQueueError_InvalidBuffer`.

### Callback Parameters

- **buf**: The buffer about to be added.
- **queue**: The queue requesting validation.
- **validationRefCon**: Contextual data.

## See Also

### Validating a Queue

- [`CMBufferQueueSetValidationHandler(_:_:)`](cmbufferqueuesetvalidationhandler(____)~c2598f.md) — A validation handler for the queue to call before enqueuing buffers.
- [`CMBufferValidationHandler`](cmbuffervalidationhandler.md) — A type alias for a handler that tests whether a buffer is in a valid state to add to a queue.
- [`CMBufferQueueSetValidationCallback(_:callback:refcon:)`](cmbufferqueuesetvalidationcallback(__callback_refcon_)~f1f37f.md) — A validation callback for the queue to call before enqueuing buffers.
