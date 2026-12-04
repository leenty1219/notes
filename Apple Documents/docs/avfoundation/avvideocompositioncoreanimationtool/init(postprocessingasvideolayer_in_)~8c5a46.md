---
title: "init(postProcessingAsVideoLayer:in:)"
path: /documentation/avfoundation/avvideocompositioncoreanimationtool/init(postprocessingasvideolayer:in:)
url: https://developer.apple.com/documentation/avfoundation/avvideocompositioncoreanimationtool/init(postprocessingasvideolayer:in:)
kind: init
module: AVFoundation
platforms: "iOS 4.0+ (deprecated 27.0), iPadOS 4.0+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.7+ (deprecated 27.0), tvOS 9.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0)"
---

# init(postProcessingAsVideoLayer:in:)

*Initializer*

Composes the composited video frame with a Core Animation layer.

**Availability:** iOS 4.0+ (deprecated 27.0), iPadOS 4.0+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.7+ (deprecated 27.0), tvOS 9.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0)

```swift
convenience init(postProcessingAsVideoLayer videoLayer: CALayer, in animationLayer: CALayer)
```

## Parameters

- `videoLayer`: A video layer.
- `animationLayer`: An animation layer.

## Return Value

A new animation tool for the composition.

## Discussion

Place composited video frames in `videoLayer` and render `animationLayer` to produce the final frame.

The `videoLayer` should be in the `animationLayer` sublayer tree. The `animationLayer` should not come from, or be added to, another layer tree.

## See Also

### Creating a composition tool

- [`init(additionalLayer:asTrackID:)`](init(additionallayer_astrackid_)~7c711f.md) — Adds a Core Animation layer to the video composition.
- [`init(postProcessingAsVideoLayers:in:)`](init(postprocessingasvideolayers_in_)~f254b1.md) — Composes the composited video frames with the Core Animation layer.
- [`init(configuration:)`](init(configuration_)~7890ba.md) — Compose the composited video frames with the Core Animation layer.
- [`AVVideoCompositionCoreAnimationTool.Configuration`](configuration.md) — Configurable properties for initializing a new AVVideoCompositionCoreAnimationTool instance.
