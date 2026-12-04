---
title: "requestMediaDataWhenReady(on:using:)"
path: /documentation/avfoundation/avsamplebufferdisplaylayer/requestmediadatawhenready(on:using:)
url: https://developer.apple.com/documentation/avfoundation/avsamplebufferdisplaylayer/requestmediadatawhenready(on:using:)
kind: method
module: AVFoundation
platforms: "iOS 8.0+ (deprecated 18.0), iPadOS 8.0+ (deprecated 18.0), Mac Catalyst 13.1+ (deprecated 18.0), macOS 10.8+ (deprecated 15.0), tvOS 10.2+ (deprecated 18.0), visionOS 1.0+ (deprecated 2.0)"
---

# requestMediaDataWhenReady(on:using:)

*Instance Method*

Instructs the target to invoke a client-supplied block repeatedly, at its convenience, in order to gather sample buffers for display.

**Availability:** iOS 8.0+ (deprecated 18.0), iPadOS 8.0+ (deprecated 18.0), Mac Catalyst 13.1+ (deprecated 18.0), macOS 10.8+ (deprecated 15.0), tvOS 10.2+ (deprecated 18.0), visionOS 1.0+ (deprecated 2.0)

```swift
func requestMediaDataWhenReady(on queue: dispatch_queue_t, using block: @escaping @Sendable () -> Void)
```

## Parameters

- `queue`: The dispatch queue.
- `block`: The block that provides media data.

## Discussion

Apple discourages the use of this symbol in iOS 17, tvOS 17, and macOS 14 and later. Use [`requestMediaDataWhenReady(on:using:)`](../avqueuedsamplebufferrendering/requestmediadatawhenready(on_using_)~1bfb4e.md) on the [`sampleBufferRenderer`](samplebufferrenderer.md) instead.

The block is expected to call the [`enqueue(_:)`](enqueue(__)~79b204.md) in order to provide media data for decompression (if necessary) and rendering while the [`isReadyForMoreMediaData`](isreadyformoremediadata.md) property remains [`true`](../../swift/true.md), or until it can provide no additional media. When the layer has decoded enough media data that it is ready for additional media data, it will invoke the block again.

By allowing the display layer to determine when to invoke the block, the implementation of incremental I/O operations is simplified when supplying synchronized media data during rendering.

If this function is called multiple times, only the last call is effective.

You invoke the [`stopRequestingMediaData()`](stoprequestingmediadata().md) method to cancel this request.

Each call to `requestMediaDataWhenReadyOnQueue:usingBlock:` must be balanced with a corresponding call to [`stopRequestingMediaData()`](stoprequestingmediadata().md).

Releasing the receiver instance without a call to [`stopRequestingMediaData()`](stoprequestingmediadata().md) will result in undefined behavior.

## See Also

### Initiating media data requests

- [`isReadyForMoreMediaData`](isreadyformoremediadata.md) — A Boolean value that indicates the readiness of the layer to accept more sample buffers. *(deprecated)*
- [`requiresFlushToResumeDecoding`](requiresflushtoresumedecoding.md) — A Boolean value that indicates whether the layer needs to flush its state to continue decoding frames. *(deprecated)*
- [`stopRequestingMediaData()`](stoprequestingmediadata().md) — Cancels any current media data request. *(deprecated)*
- [`hasSufficientMediaDataForReliablePlaybackStart`](hassufficientmediadataforreliableplaybackstart.md) — A Boolean value that indicates whether the enqueued media data meets the renderer’s preroll level. *(deprecated)*
