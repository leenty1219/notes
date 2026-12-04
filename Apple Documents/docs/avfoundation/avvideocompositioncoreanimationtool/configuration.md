---
title: "AVVideoCompositionCoreAnimationTool.Configuration"
path: /documentation/avfoundation/avvideocompositioncoreanimationtool/configuration
url: https://developer.apple.com/documentation/avfoundation/avvideocompositioncoreanimationtool/configuration
kind: struct
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+"
---

# AVVideoCompositionCoreAnimationTool.Configuration

*Structure*

Configurable properties for initializing a new AVVideoCompositionCoreAnimationTool instance.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+

```swift
struct Configuration
```

## Topics

### Creating a configuration

- [`init(postProcessingAsVideoLayer:containingLayer:)`](configuration/init(postprocessingasvideolayer_containinglayer_)~c98048.md) — Place composited video frames in videoLayer and render animationLayer to produce the final frame. Normally videoLayer should be in animationLayer’s sublayer tree. The animationLayer should not come from, or be added to, another layer tre...
- [`init(postProcessingAsVideoLayers:containingLayer:)`](configuration/init(postprocessingasvideolayers_containinglayer_)~e9f206.md) — Duplicate the composited video frames in each videoLayer and render animationLayer to produce the final frame. Normally videoLayers should be in animationLayer’s sublayer tree. The animationLayer should not come from, or be added to, ano...

### Inspecting the configuration

- [`containingLayer`](configuration/containinglayer.md) — Containing layer to be rendered into, producing the final frame.
- [`layers`](configuration/layers.md) — Layer(s) to contain the composited video frames. Frames are duplicated if there is more than one layer.

## See Also

### Creating a composition tool

- [`init(additionalLayer:asTrackID:)`](init(additionallayer_astrackid_)~7c711f.md) — Adds a Core Animation layer to the video composition.
- [`init(postProcessingAsVideoLayer:in:)`](init(postprocessingasvideolayer_in_)~8c5a46.md) — Composes the composited video frame with a Core Animation layer. *(deprecated)*
- [`init(postProcessingAsVideoLayers:in:)`](init(postprocessingasvideolayers_in_)~f254b1.md) — Composes the composited video frames with the Core Animation layer.
- [`init(configuration:)`](init(configuration_)~7890ba.md) — Compose the composited video frames with the Core Animation layer.
