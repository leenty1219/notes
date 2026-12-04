---
title: "AVSampleBufferVideoRenderer.Receiver.EnqueueResult"
path: /documentation/avfoundation/avsamplebuffervideorenderer/receiver/enqueueresult
url: https://developer.apple.com/documentation/avfoundation/avsamplebuffervideorenderer/receiver/enqueueresult
kind: enum
module: AVFoundation
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+"
---

# AVSampleBufferVideoRenderer.Receiver.EnqueueResult

*Enumeration*

A value indicating the result of a call to `enqueue(_:)` or `enqueueImmediately(_:)`.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+

```swift
enum EnqueueResult
```

## Topics

### Enqueue results

- [`AVSampleBufferVideoRenderer.Receiver.EnqueueResult.enqueued`](enqueueresult/enqueued.md) — The sample buffer was enqueued successfully.
- [`AVSampleBufferVideoRenderer.Receiver.EnqueueResult.enqueuedWithDecodeFailures(_:)`](enqueueresult/enqueuedwithdecodefailures(__)~b6a8a9.md) — The sample buffer was enqueued successfully, but the receiver failed to decode one or more previously enqueued sample buffers.
- [`AVSampleBufferVideoRenderer.Receiver.EnqueueResult.cancelledDueToFlush`](enqueueresult/cancelledduetoflush.md) — The sample buffer was not enqueued because the Receiver was flushed while the enqueue was suspended.
- [`AVSampleBufferVideoRenderer.Receiver.EnqueueResult.cancelledDueToFlushRequiredToResume(_:)`](enqueueresult/cancelledduetoflushrequiredtoresume(__)~86419b.md) — The sample buffer was not enqueued because the Receiver requires a flush to continue enqueuing samples.
- [`AVSampleBufferVideoRenderer.Receiver.EnqueueResult.cancelledDueToError(_:)`](enqueueresult/cancelledduetoerror(__)~a8460e.md) — The sample buffer was not enqueued because the Receiver failed.

## Relationships

### Conforms To

- [`Sendable`](../../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Enqueuing sample buffers

- [`enqueue(_:)`](enqueue(__)~79b204.md) — Suspends until the receiver is ready for more media data, then enqueues a sample buffer in order to render its contents.
- [`enqueueImmediately(_:)`](enqueueimmediately(__)~dbeac0.md) — Enqueues a sample buffer in order to render its contents, without waiting for the renderer to become ready for more media data.
