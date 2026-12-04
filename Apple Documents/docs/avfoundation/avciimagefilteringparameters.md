---
title: "AVCIImageFilteringParameters"
path: /documentation/avfoundation/avciimagefilteringparameters
url: https://developer.apple.com/documentation/avfoundation/avciimagefilteringparameters
kind: struct
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+"
---

# AVCIImageFilteringParameters

*Structure*

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+

```swift
struct AVCIImageFilteringParameters
```

## Topics

### Inspecting the parameters

- [`compositionTime`](avciimagefilteringparameters/compositiontime.md) — The time in the video composition corresponding to the frame being processed.
- [`renderSize`](avciimagefilteringparameters/rendersize.md) — The width and height, in pixels, of the frame being processed.
- [`sourceImage`](avciimagefilteringparameters/sourceimage.md) — The current video frame image.

## See Also

### Creating a video composition

- [`init(configuration:)`](avvideocomposition/init(configuration_)~7890ba.md) — Initialize an AVVideoComposition with a configuration.
- [`AVVideoComposition.Configuration`](avvideocomposition/configuration.md) — Configurable properties for initializing a new AVVideoComposition instance.
- [`init(applyingFiltersTo:applier:)`](avvideocomposition/init(applyingfiltersto_applier_)~e33ebf.md) — Creates a video composition configured to apply Core Image filters to each video frame of the specified asset.
- [`videoComposition(with:applyingCIFiltersWithHandler:completionHandler:)`](avvideocomposition/videocomposition(with_applyingcifilterswithhandler_completionhandler_)~5ff4f3.md) — Returns a new video composition that’s configured to apply Core Image filters to each video frame of the specified asset. *(deprecated)*
- [`AVAsynchronousCIImageFilteringRequest`](avasynchronousciimagefilteringrequest.md) — An object that supports using Core Image filters to process an individual video frame in a video composition. *(deprecated)*
- [`AVCIImageFilteringResult`](avciimagefilteringresult.md) — An output video frame processed with Core Image filtering.
- [`videoComposition(withPropertiesOf:completionHandler:)`](avvideocomposition/videocomposition(withpropertiesof_completionhandler_)~4e6abc.md) — Returns a new video composition that’s configured to present the video tracks of the specified asset.
- [`init(propertiesOf:)`](avvideocomposition/init(propertiesof_)~44748c.md) — Creates a video composition object configured to present the video tracks of the specified asset. *(deprecated)*
- [`init(asset:applyingCIFiltersWithHandler:)`](avvideocomposition/init(asset_applyingcifilterswithhandler_)~668b5f.md) — Creates a video composition configured to apply Core Image filters to each video frame of the specified asset. *(deprecated)*
