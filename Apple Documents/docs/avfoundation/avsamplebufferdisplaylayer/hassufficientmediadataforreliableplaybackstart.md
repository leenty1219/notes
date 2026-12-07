---
title: "hasSufficientMediaDataForReliablePlaybackStart"
path: /documentation/avfoundation/avsamplebufferdisplaylayer/hassufficientmediadataforreliableplaybackstart
url: https://developer.apple.com/documentation/avfoundation/avsamplebufferdisplaylayer/hassufficientmediadataforreliableplaybackstart
kind: property
module: AVFoundation
platforms: "iOS 14.5+ (deprecated 18.0), iPadOS 14.5+ (deprecated 18.0), Mac Catalyst 14.5+ (deprecated 18.0), macOS 11.3+ (deprecated 15.0), tvOS 14.5+ (deprecated 18.0), visionOS 1.0+ (deprecated 2.0)"
---

# hasSufficientMediaDataForReliablePlaybackStart

*Instance Property*

A Boolean value that indicates whether the enqueued media data meets the renderer’s preroll level.

**Availability:** iOS 14.5+ (deprecated 18.0), iPadOS 14.5+ (deprecated 18.0), Mac Catalyst 14.5+ (deprecated 18.0), macOS 11.3+ (deprecated 15.0), tvOS 14.5+ (deprecated 18.0), visionOS 1.0+ (deprecated 2.0)

```swift
var hasSufficientMediaDataForReliablePlaybackStart: Bool { get }
```

## Discussion

Apple discourages the use of this symbol in iOS 17, tvOS 17, and macOS 14 and later. Use [`hasSufficientMediaDataForReliablePlaybackStart`](../avqueuedsamplebufferrendering/hassufficientmediadataforreliableplaybackstart.md) on the [`sampleBufferRenderer`](samplebufferrenderer.md) instead.

## See Also

### Initiating media data requests

- [`requestMediaDataWhenReady(on:using:)`](requestmediadatawhenready(on_using_)~1bfb4e.md) — Instructs the target to invoke a client-supplied block repeatedly, at its convenience, in order to gather sample buffers for display. *(deprecated)*
- [`isReadyForMoreMediaData`](isreadyformoremediadata.md) — A Boolean value that indicates the readiness of the layer to accept more sample buffers. *(deprecated)*
- [`requiresFlushToResumeDecoding`](requiresflushtoresumedecoding.md) — A Boolean value that indicates whether the layer needs to flush its state to continue decoding frames. *(deprecated)*
- [`stopRequestingMediaData()`](stoprequestingmediadata().md) — Cancels any current media data request. *(deprecated)*
