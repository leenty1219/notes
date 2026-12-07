---
title: "enqueueImmediately(_:)"
path: /documentation/avfoundation/avsamplebufferaudiorenderer/receiver/enqueueimmediately(_:)
url: https://developer.apple.com/documentation/avfoundation/avsamplebufferaudiorenderer/receiver/enqueueimmediately(_:)
kind: method
module: AVFoundation
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# enqueueImmediately(_:)

*Instance Method*

Enqueues a sample buffer in order to render its contents, without waiting for the renderer to become ready for more media data.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
func enqueueImmediately(_ sampleBuffer: CMReadySampleBuffer<CMSampleBuffer.DynamicContent>) -> AVSampleBufferAudioRenderer.Receiver.EnqueueResult
```

## Parameters

- `sampleBuffer`: The sample buffer to enqueue.

## Return Value

The result of the enqueue operation.

## See Also

### Enqueuing sample buffers

- [`enqueue(_:)`](enqueue(__)~79b204.md) — Suspends until the receiver is ready for more media data, then enqueues a sample buffer in order to render its contents.
- [`AVSampleBufferAudioRenderer.Receiver.EnqueueResult`](enqueueresult.md) — A value indicating the result of a call to `enqueue(_:)` or `enqueueImmediately(_:)`.
