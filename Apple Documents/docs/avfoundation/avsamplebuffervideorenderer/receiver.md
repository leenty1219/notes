---
title: "AVSampleBufferVideoRenderer.Receiver"
path: /documentation/avfoundation/avsamplebuffervideorenderer/receiver
url: https://developer.apple.com/documentation/avfoundation/avsamplebuffervideorenderer/receiver
kind: class
module: AVFoundation
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+"
---

# AVSampleBufferVideoRenderer.Receiver

*Class*

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+

```swift
class Receiver
```

## Topics

### Enqueuing sample buffers

- [`enqueue(_:)`](receiver/enqueue(__)~79b204.md) — Suspends until the receiver is ready for more media data, then enqueues a sample buffer in order to render its contents.
- [`enqueueImmediately(_:)`](receiver/enqueueimmediately(__)~dbeac0.md) — Enqueues a sample buffer in order to render its contents, without waiting for the renderer to become ready for more media data.
- [`AVSampleBufferVideoRenderer.Receiver.EnqueueResult`](receiver/enqueueresult.md) — A value indicating the result of a call to `enqueue(_:)` or `enqueueImmediately(_:)`.

### Flushing the receiver

- [`flush()`](receiver/flush().md) — Instructs the receiver to discard pending enqueued sample buffers.
- [`flush(removingDisplayedImage:)`](receiver/flush(removingdisplayedimage_)~c30ca8.md) — Instructs the receiver to discard pending enqueued sample buffers and call the provided block when complete. This method suspends until the flush is complete.

### Observing rendering events

- [`renderingEventsAfterFinishedEnqueuing`](receiver/renderingeventsafterfinishedenqueuing.md) — A sequence of events that may occur when rendering after enqueuing samples has finished.
- [`AVSampleBufferVideoRenderer.Receiver.RenderingEvent`](receiver/renderingevent.md) — Events that might require intervention after there are no more samples to enqueue, but before rendering has finished.
