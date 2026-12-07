---
title: "enqueue(_:)"
path: /documentation/avfoundation/avsamplebufferaudiorenderer/receiver/enqueue(_:)
url: https://developer.apple.com/documentation/avfoundation/avsamplebufferaudiorenderer/receiver/enqueue(_:)
kind: method
module: AVFoundation
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# enqueue(_:)

*Instance Method*

Suspends until the receiver is ready for more media data, then enqueues a sample buffer in order to render its contents.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
nonisolated(nonsending) func enqueue(_ sampleBuffer: CMReadySampleBuffer<CMSampleBuffer.DynamicContent>) async throws -> AVSampleBufferAudioRenderer.Receiver.EnqueueResult
```

## Parameters

- `sampleBuffer`: The sample buffer to enqueue.

## Return Value

The result of the enqueue operation.

## Discussion

> **Throws**
>
> `CancellationError` if the Task was cancelled.

## See Also

### Enqueuing sample buffers

- [`enqueueImmediately(_:)`](enqueueimmediately(__)~dbeac0.md) — Enqueues a sample buffer in order to render its contents, without waiting for the renderer to become ready for more media data.
- [`AVSampleBufferAudioRenderer.Receiver.EnqueueResult`](enqueueresult.md) — A value indicating the result of a call to `enqueue(_:)` or `enqueueImmediately(_:)`.
