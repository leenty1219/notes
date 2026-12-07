---
title: "AVZoomRange"
path: /documentation/avfoundation/avzoomrange
url: https://developer.apple.com/documentation/avfoundation/avzoomrange
kind: class
module: AVFoundation
platforms: "iOS 17.2+, iPadOS 17.2+, Mac Catalyst 17.2+, macOS 14.2+, tvOS 17.2+"
---

# AVZoomRange

*Class*

An object that defines an inclusive range of zoom values.

**Availability:** iOS 17.2+, iPadOS 17.2+, Mac Catalyst 17.2+, macOS 14.2+, tvOS 17.2+

```occ
@interface AVZoomRange : NSObject
```

## Topics

### Inspecting a range

- [`minZoomFactor`](avzoomrange/minzoomfactor.md) — The range’s minimum zoom factor.
- [`maxZoomFactor`](avzoomrange/maxzoomfactor.md) — The range’s maximum zoom factor.
- [`containsZoomFactor:`](avzoomrange/containszoomfactor_~8b17aa.md) — Returns a Boolean value that indicates whether the specified zoom factor exists in the range.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

## See Also

### Determining zoom capabilities

- [`systemRecommendedVideoZoomRange`](avcapturedeviceformat/systemrecommendedvideozoomrange.md) — The system’s recommended zoom range for this device format.
- [`videoMaxZoomFactor`](avcapturedevice/format/videomaxzoomfactor.md) — A maximum zoom factor the format allows.
- [`videoZoomFactorUpscaleThreshold`](avcapturedevice/format/videozoomfactorupscalethreshold.md) — A threshold at which the system upscales pixel data.
- [`secondaryNativeResolutionZoomFactors`](avcapturedeviceformat/secondarynativeresolutionzoomfactors.md) — The zoom factors at which this device transitions to secondary native resolution modes.
- [`supportedVideoZoomRangesForDepthDataDelivery`](avcapturedeviceformat/supportedvideozoomrangesfordepthdatadelivery.md) — The zoom ranges that support the delivery of depth data.
- [`zoomFactorsOutsideOfVideoZoomRangesForDepthDeliverySupported`](avcapturedevice/format/zoomfactorsoutsideofvideozoomrangesfordepthdeliverysupported.md) — A Boolean value that indicates whether the format supports zoom factors outside the range supported for depth delivery.
