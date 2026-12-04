---
title: "init(postProcessingAsVideoLayers:in:)"
path: /documentation/avfoundation/avvideocompositioncoreanimationtool/init(postprocessingasvideolayers:in:)
url: https://developer.apple.com/documentation/avfoundation/avvideocompositioncoreanimationtool/init(postprocessingasvideolayers:in:)
kind: init
module: AVFoundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+"
---

# init(postProcessingAsVideoLayers:in:)

*Initializer*

Composes the composited video frames with the Core Animation layer.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+

```swift
convenience init(postProcessingAsVideoLayers videoLayers: [CALayer], in animationLayer: CALayer)
```

## Parameters

- `videoLayers`: An array containing the video layers
- `animationLayer`: The animation layer.

## Return Value

A new `AVVideoCompositionCoreAnimationTool` instance with the composited video frames and the rendered animation layer.

## Discussion

Duplicates the composited video frames in each videoLayer and renders animationLayer to produce the final frame. The `videoLayers` should be in `animationLayer`’s sublayer tree.

The `animationLayer` should not come from, or be added to, another layer tree.

> **Note**
>
>  On iOS, a layer instance backing a [`UIView`](../../uikit/uiview.md) usually have their content flipped, as defined by the [`contentsAreFlipped()`](../../quartzcore/calayer/contentsareflipped().md) method. It may be required to insert a [`CALayer`](../../quartzcore/calayer.md) instance with its [`isGeometryFlipped`](../../quartzcore/calayer/isgeometryflipped.md) property set to [`true`](../../swift/true.md) in the layer hierarchy to get the same result when attaching a layer to the receiver when the layer backs a [`UIView`](../../uikit/uiview.md).

## See Also

### Creating a composition tool

- [`init(additionalLayer:asTrackID:)`](init(additionallayer_astrackid_)~7c711f.md) — Adds a Core Animation layer to the video composition.
- [`init(postProcessingAsVideoLayer:in:)`](init(postprocessingasvideolayer_in_)~8c5a46.md) — Composes the composited video frame with a Core Animation layer. *(deprecated)*
- [`init(configuration:)`](init(configuration_)~7890ba.md) — Compose the composited video frames with the Core Animation layer.
- [`AVVideoCompositionCoreAnimationTool.Configuration`](configuration.md) — Configurable properties for initializing a new AVVideoCompositionCoreAnimationTool instance.
