---
title: "AVSampleBufferVideoRenderer.Receiver.EnqueueResult.enqueued"
path: /documentation/avfoundation/avsamplebuffervideorenderer/receiver/enqueueresult/enqueued
url: https://developer.apple.com/documentation/avfoundation/avsamplebuffervideorenderer/receiver/enqueueresult/enqueued
kind: case
module: AVFoundation
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+"
---

# AVSampleBufferVideoRenderer.Receiver.EnqueueResult.enqueued

*Case*

The sample buffer was enqueued successfully.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+

```swift
case enqueued
```

## See Also

### Enqueue results

- [`AVSampleBufferVideoRenderer.Receiver.EnqueueResult.enqueuedWithDecodeFailures(_:)`](enqueuedwithdecodefailures(__)~b6a8a9.md) — The sample buffer was enqueued successfully, but the receiver failed to decode one or more previously enqueued sample buffers.
- [`AVSampleBufferVideoRenderer.Receiver.EnqueueResult.cancelledDueToFlush`](cancelledduetoflush.md) — The sample buffer was not enqueued because the Receiver was flushed while the enqueue was suspended.
- [`AVSampleBufferVideoRenderer.Receiver.EnqueueResult.cancelledDueToFlushRequiredToResume(_:)`](cancelledduetoflushrequiredtoresume(__)~86419b.md) — The sample buffer was not enqueued because the Receiver requires a flush to continue enqueuing samples.
- [`AVSampleBufferVideoRenderer.Receiver.EnqueueResult.cancelledDueToError(_:)`](cancelledduetoerror(__)~a8460e.md) — The sample buffer was not enqueued because the Receiver failed.
