---
title: "isReadyForMoreMediaData"
path: /documentation/avfoundation/avqueuedsamplebufferrendering/isreadyformoremediadata
url: https://developer.apple.com/documentation/avfoundation/avqueuedsamplebufferrendering/isreadyformoremediadata
kind: property
module: AVFoundation
platforms: "iOS 11.0+ (deprecated 27.0), iPadOS 11.0+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.13+ (deprecated 27.0), tvOS 11.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0), watchOS 4.0+ (deprecated 27.0)"
---

# isReadyForMoreMediaData

*Instance Property*

A Boolean value that indicates whether the receiver is able to accept more sample buffers.

**Availability:** iOS 11.0+ (deprecated 27.0), iPadOS 11.0+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.13+ (deprecated 27.0), tvOS 11.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0), watchOS 4.0+ (deprecated 27.0)

```swift
var isReadyForMoreMediaData: Bool { get }
```

## Discussion

An object conforming to `AVQueuedSampleBufferRendering` keeps track of the occupancy levels of its internal queues for the benefit of clients that enqueue sample buffers from non-real-time sources, for example, clients that can supply sample buffers faster than they are consumed, and so need to decide when to hold back. Clients enqueueing sample buffers from non-real-time sources may hold off from generating or obtaining more sample buffers to enqueue when the value of `readyForMoreMediaData` is `NO`. It is safe to call [`enqueue(_:)`](enqueue(__)~79b204.md) when `readyForMoreMediaData` is `NO`, but don’t enqueue sample buffers without bound.

To help with control of the non-real-time supply of sample buffers, clients can call [`requestMediaDataWhenReady(on:using:)`](requestmediadatawhenready(on_using_)~1bfb4e.md) in order to specify a block that the receiver should invoke whenever it’s ready for sample buffers to be appended.

The value of `readyForMoreMediaData` often changes` from `NO` to `YES` asynchronously, as previously supplied sample buffers are decoded and rendered.

This property is not key-value observable.

## See Also

### Requesting media

- [`enqueue(_:)`](enqueue(__)~79b204.md) — Sends a sample buffer to the queue for rendering. *(deprecated)*
- [`requestMediaDataWhenReady(on:using:)`](requestmediadatawhenready(on_using_)~1bfb4e.md) — Tells the target to invoke a client-supplied block in order to gather sample buffers for playback. *(deprecated)*
- [`stopRequestingMediaData()`](stoprequestingmediadata().md) — Cancels any current [`requestMediaDataWhenReady(on:using:)`](requestmediadatawhenready(on_using_)~1bfb4e.md) call. *(deprecated)*
