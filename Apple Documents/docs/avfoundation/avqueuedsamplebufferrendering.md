---
title: "AVQueuedSampleBufferRendering"
path: /documentation/avfoundation/avqueuedsamplebufferrendering
url: https://developer.apple.com/documentation/avfoundation/avqueuedsamplebufferrendering
kind: protocol
module: AVFoundation
platforms: "iOS 11.0+ (deprecated 27.0), iPadOS 11.0+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.13+ (deprecated 27.0), tvOS 11.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0), watchOS 4.0+ (deprecated 27.0)"
---

# AVQueuedSampleBufferRendering

*Protocol*

Methods you can implement to enqueue sample buffers for presentation.

**Availability:** iOS 11.0+ (deprecated 27.0), iPadOS 11.0+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.13+ (deprecated 27.0), tvOS 11.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0), watchOS 4.0+ (deprecated 27.0)

```swift
protocol AVQueuedSampleBufferRendering : NSObjectProtocol
```

## Overview

[`AVSampleBufferDisplayLayer`](avsamplebufferdisplaylayer.md) and [`AVSampleBufferAudioRenderer`](avsamplebufferaudiorenderer.md) conform to this protocol. When used in conjunction with an [`AVSampleBufferRenderSynchronizer`](avsamplebufferrendersynchronizer.md), an object conforming to `AVQueuedSampleBufferRendering` can only be attached to a single synchronizer.

## Topics

### Requesting media

- [`isReadyForMoreMediaData`](avqueuedsamplebufferrendering/isreadyformoremediadata.md) — A Boolean value that indicates whether the receiver is able to accept more sample buffers. *(deprecated)*
- [`enqueue(_:)`](avqueuedsamplebufferrendering/enqueue(__)~79b204.md) — Sends a sample buffer to the queue for rendering. *(deprecated)*
- [`requestMediaDataWhenReady(on:using:)`](avqueuedsamplebufferrendering/requestmediadatawhenready(on_using_)~1bfb4e.md) — Tells the target to invoke a client-supplied block in order to gather sample buffers for playback. *(deprecated)*
- [`stopRequestingMediaData()`](avqueuedsamplebufferrendering/stoprequestingmediadata().md) — Cancels any current [`requestMediaDataWhenReady(on:using:)`](avqueuedsamplebufferrendering/requestmediadatawhenready(on_using_)~1bfb4e.md) call. *(deprecated)*

### Determining playback readiness

- [`hasSufficientMediaDataForReliablePlaybackStart`](avqueuedsamplebufferrendering/hassufficientmediadataforreliableplaybackstart.md) — A Boolean value that indicates whether the enqued media meets the required preroll level for reliable playback. *(deprecated)*

### Clearing queued sample buffers

- [`flush()`](avqueuedsamplebufferrendering/flush().md) — Discards all pending enqueued sample buffers. *(deprecated)*

### Indentifying the timebase

- [`timebase`](avqueuedsamplebufferrendering/timebase.md) — The timebase for a renderer. *(deprecated)*

## Relationships

### Inherits From

- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

### Conforming Types

- [`AVSampleBufferAudioRenderer`](avsamplebufferaudiorenderer.md) — An object used to decompress audio and play compressed or uncompressed audio.
- [`AVSampleBufferDisplayLayer`](avsamplebufferdisplaylayer.md) — An object that displays compressed or uncompressed video frames.
- [`AVSampleBufferVideoRenderer`](avsamplebuffervideorenderer.md) — An object that enqueues video sample buffers for rendering.

## See Also

### Presentation

- [`AVSampleBufferRenderSynchronizer`](avsamplebufferrendersynchronizer.md) — An object used to synchronize multiple queued sample buffers to a single timeline.
- [`AVSampleBufferDisplayLayer`](avsamplebufferdisplaylayer.md) — An object that displays compressed or uncompressed video frames.
- [`AVSampleBufferVideoRenderer`](avsamplebuffervideorenderer.md) — An object that enqueues video sample buffers for rendering.
- [`AVSampleBufferAudioRenderer`](avsamplebufferaudiorenderer.md) — An object used to decompress audio and play compressed or uncompressed audio.
