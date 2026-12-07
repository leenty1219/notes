---
title: "init(configuration:)"
path: /documentation/avfoundation/avvideocompositioncoreanimationtool/init(configuration:)
url: https://developer.apple.com/documentation/avfoundation/avvideocompositioncoreanimationtool/init(configuration:)
kind: init
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+"
---

# init(configuration:)

*Initializer*

Compose the composited video frames with the Core Animation layer.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+

```swift
convenience init(configuration: sending AVVideoCompositionCoreAnimationTool.Configuration)
```

## See Also

### Creating a composition tool

- [`init(additionalLayer:asTrackID:)`](init(additionallayer_astrackid_)~7c711f.md) — Adds a Core Animation layer to the video composition.
- [`init(postProcessingAsVideoLayer:in:)`](init(postprocessingasvideolayer_in_)~8c5a46.md) — Composes the composited video frame with a Core Animation layer. *(deprecated)*
- [`init(postProcessingAsVideoLayers:in:)`](init(postprocessingasvideolayers_in_)~f254b1.md) — Composes the composited video frames with the Core Animation layer.
- [`AVVideoCompositionCoreAnimationTool.Configuration`](configuration.md) — Configurable properties for initializing a new AVVideoCompositionCoreAnimationTool instance.
