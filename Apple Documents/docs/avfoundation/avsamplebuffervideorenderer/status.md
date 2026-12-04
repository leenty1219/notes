---
title: "status"
path: /documentation/avfoundation/avsamplebuffervideorenderer/status
url: https://developer.apple.com/documentation/avfoundation/avsamplebuffervideorenderer/status
kind: property
module: AVFoundation
platforms: "iOS 17.0+ (deprecated 27.0), iPadOS 17.0+ (deprecated 27.0), Mac Catalyst 17.0+ (deprecated 27.0), macOS 14.0+ (deprecated 27.0), tvOS 17.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0)"
---

# status

*Instance Property*

A status value that indicates whether this object can enqueue and render sample buffers.

**Availability:** iOS 17.0+ (deprecated 27.0), iPadOS 17.0+ (deprecated 27.0), Mac Catalyst 17.0+ (deprecated 27.0), macOS 14.0+ (deprecated 27.0), tvOS 17.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0)

```swift
var status: AVQueuedSampleBufferRenderingStatus { get }
```

## Discussion

If the status is [`AVQueuedSampleBufferRenderingStatus.failed`](../avqueuedsamplebufferrenderingstatus/failed.md), check the value of the [`error`](error.md) property to determine the failure. To resume rendering sample buffers after a failure, you must first reset the status to [`AVQueuedSampleBufferRenderingStatus.unknown`](../avqueuedsamplebufferrenderingstatus/unknown.md), which you do by invoking [`flush()`](../avqueuedsamplebufferrendering/flush().md) on the video renderer.

This property is key-value observable.

## See Also

### Inspecting the status

- [`error`](error.md) — An object the describes the error that caused the rendering failure. *(deprecated)*
