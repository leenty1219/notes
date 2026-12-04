---
title: "videoZoomFactorUpscaleThreshold"
path: /documentation/avfoundation/avcapturedevice/format/videozoomfactorupscalethreshold
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/format/videozoomfactorupscalethreshold
kind: property
module: AVFoundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 14.0+, tvOS 17.0+"
---

# videoZoomFactorUpscaleThreshold

*Instance Property*

A threshold at which the system upscales pixel data.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 14.0+, tvOS 17.0+

```swift
var videoZoomFactorUpscaleThreshold: CGFloat { get }
```

## Discussion

The device achieves a zoom effect by cropping around the center of the image captured by the sensor. At low zoom factors, the cropped images is equal to or larger than the output size. At higher zoom factors, the device must scale the cropped image up to the output size, resulting in a loss of image quality. This property indicates the factors at which upscaling occurs.

## See Also

### Determining zoom capabilities

- [`systemRecommendedVideoZoomRange`](systemrecommendedvideozoomrange.md) — The system’s recommended zoom range for this device format.
- [`videoMaxZoomFactor`](videomaxzoomfactor.md) — A maximum zoom factor the format allows.
- [`secondaryNativeResolutionZoomFactors`](secondarynativeresolutionzoomfactors.md) — The zoom factors at which this device transitions to secondary native resolution modes.
- [`supportedVideoZoomRangesForDepthDataDelivery`](supportedvideozoomrangesfordepthdatadelivery.md) — The zoom ranges that support the delivery of depth data.
- [`zoomFactorsOutsideOfVideoZoomRangesForDepthDeliverySupported`](zoomfactorsoutsideofvideozoomrangesfordepthdeliverysupported.md) — A Boolean value that indicates whether the format supports zoom factors outside the range supported for depth delivery.
