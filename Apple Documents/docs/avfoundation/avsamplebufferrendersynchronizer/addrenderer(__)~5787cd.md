---
title: "addRenderer(_:)"
path: /documentation/avfoundation/avsamplebufferrendersynchronizer/addrenderer(_:)
url: https://developer.apple.com/documentation/avfoundation/avsamplebufferrendersynchronizer/addrenderer(_:)
kind: method
module: AVFoundation
platforms: "iOS 11.0+ (deprecated 27.0), iPadOS 11.0+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.13+ (deprecated 27.0), tvOS 11.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0), watchOS 4.0+ (deprecated 27.0)"
---

# addRenderer(_:)

*Instance Method*

Adds a renderer to the list of renderers under the synchronizer’s control.

**Availability:** iOS 11.0+ (deprecated 27.0), iPadOS 11.0+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.13+ (deprecated 27.0), tvOS 11.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0), watchOS 4.0+ (deprecated 27.0)

```swift
func addRenderer(_ renderer: any AVQueuedSampleBufferRendering)
```

## Parameters

- `renderer`: The render to be added.

## Discussion

This method can be called while [`rate`](rate.md) is not `0.0`.

## See Also

### Managing renderers

- [`renderers`](renderers.md) — An array of queued sample buffer renderers currently attached to the synchronizer. *(deprecated)*
- [`removeRenderer(_:at:completionHandler:)`](removerenderer(__at_completionhandler_)~8e4883.md) — Removes a renderer from the synchronizer. *(deprecated)*
