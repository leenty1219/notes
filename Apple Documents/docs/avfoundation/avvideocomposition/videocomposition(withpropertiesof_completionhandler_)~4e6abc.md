---
title: "videoComposition(withPropertiesOf:completionHandler:)"
path: /documentation/avfoundation/avvideocomposition/videocomposition(withpropertiesof:completionhandler:)
url: https://developer.apple.com/documentation/avfoundation/avvideocomposition/videocomposition(withpropertiesof:completionhandler:)
kind: method
module: AVFoundation
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+"
---

# videoComposition(withPropertiesOf:completionHandler:)

*Type Method*

Returns a new video composition that’s configured to present the video tracks of the specified asset.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+

```swift
class func videoComposition(withPropertiesOf asset: AVAsset, completionHandler: @escaping @Sendable (AVVideoComposition?, (any Error)?) -> Void)
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS*

```swift
class func videoComposition(withPropertiesOf asset: AVAsset) async throws -> AVVideoComposition
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS*

## Parameters

- `asset`: An asset to create a video composition for.
- `completionHandler`: A callback the system invokes with the created video composition, or an error if a failure occurs.

## Discussion

This method creates the video composition object and configures it with the values and instructions suitable for presenting the video tracks of the specified asset. The returned object contains instructions that respect the spatial properties and time ranges of the specified asset’s video tracks. It also configures the object properties in the following way:

- The value of the [`frameDuration`](frameduration.md) property is short enough to accommodate the greatest nominal frame rate value among the asset’s video tracks, as indicated by the [`nominalFrameRate`](../avpartialasyncproperty/nominalframerate.md) property of each track. If all its tracks have a nominal frame rate of `0`, it uses a frame rate of 30 frames per second, with the frame duration set accordingly.
- The value of the [`renderSize`](rendersize.md) property depends on whether the asset is an [`AVComposition`](../avcomposition.md) object. For an [`AVComposition`](../avcomposition.md), the render size is the composition’s [`naturalSize`](../avcomposition/naturalsize.md) value, and for other assets, its a size large enough to encompass all of its video tracks.
- The value of the [`renderScale`](renderscale.md) property is `1.0`.
- The value of the [`animationTool`](animationtool.md) property is `nil`.

> **Note**
>
>  If you specify an asset that doesn’t contain video tracks, this method returns a video composition with no instructions.

## See Also

### Creating a video composition

- [`init(configuration:)`](init(configuration_)~7890ba.md) — Initialize an AVVideoComposition with a configuration.
- [`AVVideoComposition.Configuration`](configuration.md) — Configurable properties for initializing a new AVVideoComposition instance.
- [`init(applyingFiltersTo:applier:)`](init(applyingfiltersto_applier_)~e33ebf.md) — Creates a video composition configured to apply Core Image filters to each video frame of the specified asset.
- [`videoComposition(with:applyingCIFiltersWithHandler:completionHandler:)`](videocomposition(with_applyingcifilterswithhandler_completionhandler_)~5ff4f3.md) — Returns a new video composition that’s configured to apply Core Image filters to each video frame of the specified asset. *(deprecated)*
- [`AVAsynchronousCIImageFilteringRequest`](../avasynchronousciimagefilteringrequest.md) — An object that supports using Core Image filters to process an individual video frame in a video composition. *(deprecated)*
- [`AVCIImageFilteringParameters`](../avciimagefilteringparameters.md)
- [`AVCIImageFilteringResult`](../avciimagefilteringresult.md) — An output video frame processed with Core Image filtering.
- [`init(propertiesOf:)`](init(propertiesof_)~44748c.md) — Creates a video composition object configured to present the video tracks of the specified asset. *(deprecated)*
- [`init(asset:applyingCIFiltersWithHandler:)`](init(asset_applyingcifilterswithhandler_)~668b5f.md) — Creates a video composition configured to apply Core Image filters to each video frame of the specified asset. *(deprecated)*
