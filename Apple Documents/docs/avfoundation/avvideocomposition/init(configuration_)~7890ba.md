---
title: "init(configuration:)"
path: /documentation/avfoundation/avvideocomposition/init(configuration:)
url: https://developer.apple.com/documentation/avfoundation/avvideocomposition/init(configuration:)
kind: init
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+"
---

# init(configuration:)

*Initializer*

Initialize an AVVideoComposition with a configuration.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+

```swift
convenience init(configuration: AVVideoComposition.Configuration)
```

## Parameters

- `configuration`: Contains the property values for a new AVVideoComposition.

## See Also

### Creating a video composition

- [`AVVideoComposition.Configuration`](configuration.md) — Configurable properties for initializing a new AVVideoComposition instance.
- [`init(applyingFiltersTo:applier:)`](init(applyingfiltersto_applier_)~e33ebf.md) — Creates a video composition configured to apply Core Image filters to each video frame of the specified asset.
- [`videoComposition(with:applyingCIFiltersWithHandler:completionHandler:)`](videocomposition(with_applyingcifilterswithhandler_completionhandler_)~5ff4f3.md) — Returns a new video composition that’s configured to apply Core Image filters to each video frame of the specified asset. *(deprecated)*
- [`AVAsynchronousCIImageFilteringRequest`](../avasynchronousciimagefilteringrequest.md) — An object that supports using Core Image filters to process an individual video frame in a video composition. *(deprecated)*
- [`AVCIImageFilteringParameters`](../avciimagefilteringparameters.md)
- [`AVCIImageFilteringResult`](../avciimagefilteringresult.md) — An output video frame processed with Core Image filtering.
- [`videoComposition(withPropertiesOf:completionHandler:)`](videocomposition(withpropertiesof_completionhandler_)~4e6abc.md) — Returns a new video composition that’s configured to present the video tracks of the specified asset.
- [`init(propertiesOf:)`](init(propertiesof_)~44748c.md) — Creates a video composition object configured to present the video tracks of the specified asset. *(deprecated)*
- [`init(asset:applyingCIFiltersWithHandler:)`](init(asset_applyingcifilterswithhandler_)~668b5f.md) — Creates a video composition configured to apply Core Image filters to each video frame of the specified asset. *(deprecated)*
