---
title: "stopRequestingMediaData()"
path: /documentation/avfoundation/avsamplebufferdisplaylayer/stoprequestingmediadata()
url: https://developer.apple.com/documentation/avfoundation/avsamplebufferdisplaylayer/stoprequestingmediadata()
kind: method
module: AVFoundation
platforms: "iOS 8.0+ (deprecated 18.0), iPadOS 8.0+ (deprecated 18.0), Mac Catalyst 13.1+ (deprecated 18.0), macOS 10.8+ (deprecated 15.0), tvOS 10.2+ (deprecated 18.0), visionOS 1.0+ (deprecated 2.0)"
---

# stopRequestingMediaData()

*Instance Method*

Cancels any current media data request.

**Availability:** iOS 8.0+ (deprecated 18.0), iPadOS 8.0+ (deprecated 18.0), Mac Catalyst 13.1+ (deprecated 18.0), macOS 10.8+ (deprecated 15.0), tvOS 10.2+ (deprecated 18.0), visionOS 1.0+ (deprecated 2.0)

```swift
func stopRequestingMediaData()
```

## Discussion

Apple discourages the use of this symbol in iOS 17, tvOS 17, and macOS 14 and later. Use [`stopRequestingMediaData()`](../avqueuedsamplebufferrendering/stoprequestingmediadata().md) on the [`sampleBufferRenderer`](samplebufferrenderer.md) instead.

This method cancels any current [`requestMediaDataWhenReady(on:using:)`](requestmediadatawhenready(on_using_)~1bfb4e.md) call. Each invocation of [`requestMediaDataWhenReady(on:using:)`](requestmediadatawhenready(on_using_)~1bfb4e.md) must be balanced by a call to this method.

This method may be called from within the [`requestMediaDataWhenReady(on:using:)`](requestmediadatawhenready(on_using_)~1bfb4e.md) method’s block or from outside the block.

## See Also

### Initiating media data requests

- [`requestMediaDataWhenReady(on:using:)`](requestmediadatawhenready(on_using_)~1bfb4e.md) — Instructs the target to invoke a client-supplied block repeatedly, at its convenience, in order to gather sample buffers for display. *(deprecated)*
- [`isReadyForMoreMediaData`](isreadyformoremediadata.md) — A Boolean value that indicates the readiness of the layer to accept more sample buffers. *(deprecated)*
- [`requiresFlushToResumeDecoding`](requiresflushtoresumedecoding.md) — A Boolean value that indicates whether the layer needs to flush its state to continue decoding frames. *(deprecated)*
- [`hasSufficientMediaDataForReliablePlaybackStart`](hassufficientmediadataforreliableplaybackstart.md) — A Boolean value that indicates whether the enqueued media data meets the renderer’s preroll level. *(deprecated)*
