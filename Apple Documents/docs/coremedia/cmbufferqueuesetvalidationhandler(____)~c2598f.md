---
title: "CMBufferQueueSetValidationHandler(_:_:)"
path: /documentation/coremedia/cmbufferqueuesetvalidationhandler(_:_:)
url: https://developer.apple.com/documentation/coremedia/cmbufferqueuesetvalidationhandler(_:_:)
kind: func
module: Core Media
platforms: "iOS 12.2+, iPadOS 12.2+, Mac Catalyst 13.1+, macOS 10.14.4+, tvOS 12.2+, visionOS 1.0+, watchOS 6.0+"
---

# CMBufferQueueSetValidationHandler(_:_:)

*Function*

A validation handler for the queue to call before enqueuing buffers.

**Availability:** iOS 12.2+, iPadOS 12.2+, Mac Catalyst 13.1+, macOS 10.14.4+, tvOS 12.2+, visionOS 1.0+, watchOS 6.0+

```swift
func CMBufferQueueSetValidationHandler(_ queue: CMBufferQueue, _ handler: @escaping CMBufferValidationHandler) -> OSStatus
```

## See Also

### Validating a Queue

- [`CMBufferValidationHandler`](cmbuffervalidationhandler.md) — A type alias for a handler that tests whether a buffer is in a valid state to add to a queue.
- [`CMBufferQueueSetValidationCallback(_:callback:refcon:)`](cmbufferqueuesetvalidationcallback(__callback_refcon_)~f1f37f.md) — A validation callback for the queue to call before enqueuing buffers.
- [`CMBufferValidationCallback`](cmbuffervalidationcallback.md) — A type alias for a callback that tests whether a buffer is in a valid state to add to a queue.
