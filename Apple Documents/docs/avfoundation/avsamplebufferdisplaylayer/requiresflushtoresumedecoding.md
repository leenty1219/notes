---
title: "requiresFlushToResumeDecoding"
path: /documentation/avfoundation/avsamplebufferdisplaylayer/requiresflushtoresumedecoding
url: https://developer.apple.com/documentation/avfoundation/avsamplebufferdisplaylayer/requiresflushtoresumedecoding
kind: property
module: AVFoundation
platforms: "iOS 14.0+ (deprecated 18.0), iPadOS 14.0+ (deprecated 18.0), Mac Catalyst 14.0+ (deprecated 18.0), macOS 11.0+ (deprecated 15.0), tvOS 14.0+ (deprecated 18.0), visionOS 1.0+ (deprecated 2.0)"
---

# requiresFlushToResumeDecoding

*Instance Property*

A Boolean value that indicates whether the layer needs to flush its state to continue decoding frames.

**Availability:** iOS 14.0+ (deprecated 18.0), iPadOS 14.0+ (deprecated 18.0), Mac Catalyst 14.0+ (deprecated 18.0), macOS 11.0+ (deprecated 15.0), tvOS 14.0+ (deprecated 18.0), visionOS 1.0+ (deprecated 2.0)

```swift
var requiresFlushToResumeDecoding: Bool { get }
```

## Discussion

Apple discourages the use of this symbol in iOS 17, tvOS 17, and macOS 14 and later. Use [`requiresFlushToResumeDecoding`](../avsamplebuffervideorenderer/requiresflushtoresumedecoding.md) on the [`sampleBufferRenderer`](samplebufferrenderer.md) instead.

When an app enters a state where use of video decoder resources isn’t permissible, the value of this property changes to [`true`](../../swift/true.md) and the display layer’s status changes to a [`AVQueuedSampleBufferRenderingStatus.failed`](../avqueuedsamplebufferrenderingstatus/failed.md) state.

To resume rendering sample buffers using the display layer after this property’s value is [`true`](../../swift/true.md), apps must first reset the display layer’s status to [`AVQueuedSampleBufferRenderingStatus.unknown`](../avqueuedsamplebufferrenderingstatus/unknown.md), which you do by calling the layer’s [`flush()`](flush().md) method.

This property isn’t key-value observable. Instead, observe changes to this property value by observing notifications of type [`AVSampleBufferDisplayLayerRequiresFlushToResumeDecodingDidChangeNotification`](../avsamplebufferdisplaylayerrequiresflushtoresumedecodingdidchangenotification.md).

## See Also

### Initiating media data requests

- [`requestMediaDataWhenReady(on:using:)`](requestmediadatawhenready(on_using_)~1bfb4e.md) — Instructs the target to invoke a client-supplied block repeatedly, at its convenience, in order to gather sample buffers for display. *(deprecated)*
- [`isReadyForMoreMediaData`](isreadyformoremediadata.md) — A Boolean value that indicates the readiness of the layer to accept more sample buffers. *(deprecated)*
- [`stopRequestingMediaData()`](stoprequestingmediadata().md) — Cancels any current media data request. *(deprecated)*
- [`hasSufficientMediaDataForReliablePlaybackStart`](hassufficientmediadataforreliableplaybackstart.md) — A Boolean value that indicates whether the enqueued media data meets the renderer’s preroll level. *(deprecated)*
