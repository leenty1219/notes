---
title: "init(asset:applyingCIFiltersWithHandler:)"
path: /documentation/avfoundation/avmutablevideocomposition/init(asset:applyingcifilterswithhandler:)
url: https://developer.apple.com/documentation/avfoundation/avmutablevideocomposition/init(asset:applyingcifilterswithhandler:)
kind: init
module: AVFoundation
platforms: "iOS 9.0+ (deprecated 18.0), iPadOS 9.0+ (deprecated 18.0), Mac Catalyst 13.1+ (deprecated 18.0), macOS 10.11+ (deprecated 15.0), tvOS 9.0+ (deprecated 18.0)"
---

# init(asset:applyingCIFiltersWithHandler:)

*Initializer*

Creates a mutable video composition configured to apply Core Image filters to each video frame of the specified asset.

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

To process video frames using Core Image filters—whether for display or export—create a composition with this method. AVFoundation calls your applier block once for each frame to be displayed (or processed for export) from the asset’s first enabled video track. In that block, you access the video frame and return a filtered result using the provided [`AVAsynchronousCIImageFilteringRequest`](../avasynchronousciimagefilteringrequest.md) object. Use that object’s [`sourceImage`](../avasynchronousciimagefilteringrequest/sourceimage.md) property to get the video frame in the form of a CIImage object you can apply filters to. Pass the result of your filters to the `request` object’s [`finish(with:context:)`](../avasynchronousciimagefilteringrequest/finish(with_context_)~07d9e0.md) method. (If your filter rendering fails, call the `request` object’s [`finish(with:)`](../avasynchronousciimagefilteringrequest/finish(with_)~278a92.md) method if you cannot apply filters.)

Creating a composition with this method sets values for the following properties:

- The [`frameDuration`](frameduration.md) property is set to accommodate the [`nominalFrameRate`](../avassettrack/nominalframerate.md) value for the asset’s first enabled video track. If the nominal frame rate is zero, AVFoundation uses a default framerate of 30 fps.
- The [`renderSize`](rendersize.md) property is set to a size that encompasses the asset’s first enabled video track, respecting the track’s [`preferredTransform`](../avassettrack/preferredtransform.md) property.
- The [`animationTool`](animationtool.md) property is set to `1.0`.

## See Also

### Creating a video composition

- [`videoComposition(withPropertiesOf:completionHandler:)`](videocomposition(withpropertiesof_completionhandler_)~4e6abc.md) — Returns a new video composition that’s configured to present the video tracks of the specified asset. *(deprecated)*
- [`videoComposition(withPropertiesOf:prototypeInstruction:completionHandler:)`](videocomposition(withpropertiesof_prototypeinstruction_completionhandler_)~f00f19.md) — Returns a new mutable video composition with the specified asset properties and a prototype video composition instruction. *(deprecated)*
- [`videoComposition(with:applyingCIFiltersWithHandler:completionHandler:)`](videocomposition(with_applyingcifilterswithhandler_completionhandler_)~5ff4f3.md) — Returns a new video composition that’s configured to apply Core Image filters to each video frame of the specified asset.
- [`init(propertiesOf:)`](init(propertiesof_)~44748c.md) — Creates a mutable video composition with the specified asset properties. *(deprecated)*
- [`init(propertiesOf:prototypeInstruction:)`](init(propertiesof_prototypeinstruction_)~9d233b.md) — Creates a mutable video composition with the specified asset properties and a prototype video composition instruction. *(deprecated)*
