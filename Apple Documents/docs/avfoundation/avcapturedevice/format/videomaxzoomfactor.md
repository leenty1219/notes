---
title: "videoMaxZoomFactor"
path: /documentation/avfoundation/avcapturedevice/format/videomaxzoomfactor
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/format/videomaxzoomfactor
kind: property
module: AVFoundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 14.0+, tvOS 17.0+"
---

# videoMaxZoomFactor

*Instance Property*

A maximum zoom factor the format allows.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 14.0+, tvOS 17.0+

```swift
var videoMaxZoomFactor: CGFloat { get }
```

## Discussion

A maximum factor of `1.0` indicates that the format isn’t capable of zooming.

## See Also

### Determining zoom capabilities

- [`systemRecommendedVideoZoomRange`](systemrecommendedvideozoomrange.md) — The system’s recommended zoom range for this device format.
- [`videoZoomFactorUpscaleThreshold`](videozoomfactorupscalethreshold.md) — A threshold at which the system upscales pixel data.
- [`secondaryNativeResolutionZoomFactors`](secondarynativeresolutionzoomfactors.md) — The zoom factors at which this device transitions to secondary native resolution modes.
- [`supportedVideoZoomRangesForDepthDataDelivery`](supportedvideozoomrangesfordepthdatadelivery.md) — The zoom ranges that support the delivery of depth data.
- [`zoomFactorsOutsideOfVideoZoomRangesForDepthDeliverySupported`](zoomfactorsoutsideofvideozoomrangesfordepthdeliverysupported.md) — A Boolean value that indicates whether the format supports zoom factors outside the range supported for depth delivery.
