---
title: "AVSampleBufferAudioRenderer.Receiver.EnqueueResult"
path: /documentation/avfoundation/avsamplebufferaudiorenderer/receiver/enqueueresult
url: https://developer.apple.com/documentation/avfoundation/avsamplebufferaudiorenderer/receiver/enqueueresult
kind: enum
module: AVFoundation
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# AVSampleBufferAudioRenderer.Receiver.EnqueueResult

*Enumeration*

A value indicating the result of a call to `enqueue(_:)` or `enqueueImmediately(_:)`.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
enum EnqueueResult
```

## Topics

### Enqueue results

- [`AVSampleBufferAudioRenderer.Receiver.EnqueueResult.enqueued`](enqueueresult/enqueued.md) — The sample buffer was enqueued successfully.
- [`AVSampleBufferAudioRenderer.Receiver.EnqueueResult.enqueuedWithSuggestedFlush(_:)`](enqueueresult/enqueuedwithsuggestedflush(__)~73911e.md) — The sample buffer was enqueued successfully, but the receiver suggests that the client flush and re-enqueue.
- [`AVSampleBufferAudioRenderer.Receiver.EnqueueResult.cancelledDueToFlush`](enqueueresult/cancelledduetoflush.md) — The sample buffer was not enqueued because the Receiver was flushed while the enqueue was suspended.
- [`AVSampleBufferAudioRenderer.Receiver.EnqueueResult.cancelledDueToError(_:)`](enqueueresult/cancelledduetoerror(__)~a8460e.md) — The sample buffer was not enqueued because the Receiver failed.

## Relationships

### Conforms To

- [`Sendable`](../../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Enqueuing sample buffers

- [`enqueue(_:)`](enqueue(__)~79b204.md) — Suspends until the receiver is ready for more media data, then enqueues a sample buffer in order to render its contents.
- [`enqueueImmediately(_:)`](enqueueimmediately(__)~dbeac0.md) — Enqueues a sample buffer in order to render its contents, without waiting for the renderer to become ready for more media data.
