---
title: "AVSampleBufferAudioRenderer.Receiver.EnqueueResult.cancelledDueToFlush"
path: /documentation/avfoundation/avsamplebufferaudiorenderer/receiver/enqueueresult/cancelledduetoflush
url: https://developer.apple.com/documentation/avfoundation/avsamplebufferaudiorenderer/receiver/enqueueresult/cancelledduetoflush
kind: case
module: AVFoundation
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# AVSampleBufferAudioRenderer.Receiver.EnqueueResult.cancelledDueToFlush

*Case*

The sample buffer was not enqueued because the Receiver was flushed while the enqueue was suspended.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
case cancelledDueToFlush
```

## See Also

### Enqueue results

- [`AVSampleBufferAudioRenderer.Receiver.EnqueueResult.enqueued`](enqueued.md) — The sample buffer was enqueued successfully.
- [`AVSampleBufferAudioRenderer.Receiver.EnqueueResult.enqueuedWithSuggestedFlush(_:)`](enqueuedwithsuggestedflush(__)~73911e.md) — The sample buffer was enqueued successfully, but the receiver suggests that the client flush and re-enqueue.
- [`AVSampleBufferAudioRenderer.Receiver.EnqueueResult.cancelledDueToError(_:)`](cancelledduetoerror(__)~a8460e.md) — The sample buffer was not enqueued because the Receiver failed.
