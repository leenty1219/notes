---
title: "init(asset:applyingCIFiltersWithHandler:)"
path: /documentation/avfoundation/avvideocomposition/init(asset:applyingcifilterswithhandler:)
url: https://developer.apple.com/documentation/avfoundation/avvideocomposition/init(asset:applyingcifilterswithhandler:)
kind: init
module: AVFoundation
platforms: "iOS 9.0+ (deprecated 18.0), iPadOS 9.0+ (deprecated 18.0), Mac Catalyst 13.1+ (deprecated 18.0), macOS 10.11+ (deprecated 15.0), tvOS 9.0+ (deprecated 18.0)"
---

# init(asset:applyingCIFiltersWithHandler:)

*Initializer*

Creates a video composition configured to apply Core Image filters to each video frame of the specified asset.

**Availability:** iOS 9.0+ (deprecated 18.0), iPadOS 9.0+ (deprecated 18.0), Mac Catalyst 13.1+ (deprecated 18.0), macOS 10.11+ (deprecated 15.0), tvOS 9.0+ (deprecated 18.0)

```swift
init(asset: AVAsset, applyingCIFiltersWithHandler applier: @escaping @Sendable (AVAsynchronousCIImageFilteringRequest) -> Void)
```

## Parameters

- `asset`: The asset whose configuration matches the intended use of the video composition.
- `applier`: A block that AVFoundation calls when processing each video frame.

  The block takes a single parameter and has no return value:

  - **request**: An [`AVAsynchronousCIImageFilteringRequest`](../avasynchronousciimagefilteringrequest.md) object representing the frame to be processed.

## Return Value

A new video composition object.

## Discussion

Apple discourages using this method in iOS 16, tvOS 16, and macOS 13 or later. Create a video composition asynchronously using [`videoComposition(with:applyingCIFiltersWithHandler:completionHandler:)`](videocomposition(with_applyingcifilterswithhandler_completionhandler_)~5ff4f3.md) instead.

To process video frames using Core Image filters—whether for display or export—create a composition with this method. AVFoundation calls your applier block one time for each frame to display (or processed for export) from the asset’s first enabled video track. In that block, you access the video frame and return a filtered result using the provided [`AVAsynchronousCIImageFilteringRequest`](../avasynchronousciimagefilteringrequest.md) object. Use that object’s [`sourceImage`](../avasynchronousciimagefilteringrequest/sourceimage.md) property to get the video frame in the form of a [`CIImage`](../../coreimage/ciimage.md) object you can apply filters to. Pass the result of your filters to the `request` object’s [`finish(with:context:)`](../avasynchronousciimagefilteringrequest/finish(with_context_)~07d9e0.md) method. (If your filter rendering fails, call the `request` object’s [`finish(with:)`](../avasynchronousciimagefilteringrequest/finish(with_)~278a92.md) method if you can’t apply filters).

Creating a composition with this method sets values for the following properties:

- The value of the [`frameDuration`](frameduration.md) property accommodates the [`nominalFrameRate`](../avassettrack/nominalframerate.md) value for the asset’s first enabled video track. If the nominal frame rate is zero, AVFoundation uses a default frame rate of 30 fps.
- The [`renderSize`](rendersize.md) property value a size that encompasses the asset’s first enabled video track, respecting the track’s [`preferredTransform`](../avassettrack/preferredtransform.md) property.
- The [`renderScale`](renderscale.md) property value is `1.0`.

## See Also

### Creating a video composition

- [`init(configuration:)`](init(configuration_)~7890ba.md) — Initialize an AVVideoComposition with a configuration.
- [`AVVideoComposition.Configuration`](configuration.md) — Configurable properties for initializing a new AVVideoComposition instance.
- [`init(applyingFiltersTo:applier:)`](init(applyingfiltersto_applier_)~e33ebf.md) — Creates a video composition configured to apply Core Image filters to each video frame of the specified asset.
- [`videoComposition(with:applyingCIFiltersWithHandler:completionHandler:)`](videocomposition(with_applyingcifilterswithhandler_completionhandler_)~5ff4f3.md) — Returns a new video composition that’s configured to apply Core Image filters to each video frame of the specified asset. *(deprecated)*
- [`AVAsynchronousCIImageFilteringRequest`](../avasynchronousciimagefilteringrequest.md) — An object that supports using Core Image filters to process an individual video frame in a video composition. *(deprecated)*
- [`AVCIImageFilteringParameters`](../avciimagefilteringparameters.md)
- [`AVCIImageFilteringResult`](../avciimagefilteringresult.md) — An output video frame processed with Core Image filtering.
- [`videoComposition(withPropertiesOf:completionHandler:)`](videocomposition(withpropertiesof_completionhandler_)~4e6abc.md) — Returns a new video composition that’s configured to present the video tracks of the specified asset.
- [`init(propertiesOf:)`](init(propertiesof_)~44748c.md) — Creates a video composition object configured to present the video tracks of the specified asset. *(deprecated)*
