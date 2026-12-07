---
title: "requestMediaDataWhenReady(on:using:)"
path: /documentation/avfoundation/avqueuedsamplebufferrendering/requestmediadatawhenready(on:using:)
url: https://developer.apple.com/documentation/avfoundation/avqueuedsamplebufferrendering/requestmediadatawhenready(on:using:)
kind: method
module: AVFoundation
platforms: "iOS 11.0+ (deprecated 27.0), iPadOS 11.0+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.13+ (deprecated 27.0), tvOS 11.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0), watchOS 4.0+ (deprecated 27.0)"
---

# requestMediaDataWhenReady(on:using:)

*Instance Method*

Tells the target to invoke a client-supplied block in order to gather sample buffers for playback.

**Availability:** iOS 11.0+ (deprecated 27.0), iPadOS 11.0+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.13+ (deprecated 27.0), tvOS 11.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0), watchOS 4.0+ (deprecated 27.0)

```swift
func requestMediaDataWhenReady(on queue: dispatch_queue_t, using block: @escaping @Sendable () -> Void)
```

## Parameters

- `queue`: The dispatch queue.
- `block`: A block that enqueues sample buffers until the receiver is no longer ready or there is no more data to supply.

## Discussion

When this method is called multiple times, only the last call is implemented. Pair each call to [`requestMediaDataWhenReady(on:using:)`](requestmediadatawhenready(on_using_)~1bfb4e.md) with a corresponding call to [`stopRequestingMediaData()`](stoprequestingmediadata().md). Releasing the `AVQueuedSampleBufferRendering` object without a call to `stopRequestingMediaData` results in undefined behavior.

## See Also

### Requesting media

- [`isReadyForMoreMediaData`](isreadyformoremediadata.md) — A Boolean value that indicates whether the receiver is able to accept more sample buffers. *(deprecated)*
- [`enqueue(_:)`](enqueue(__)~79b204.md) — Sends a sample buffer to the queue for rendering. *(deprecated)*
- [`stopRequestingMediaData()`](stoprequestingmediadata().md) — Cancels any current [`requestMediaDataWhenReady(on:using:)`](requestmediadatawhenready(on_using_)~1bfb4e.md) call. *(deprecated)*
