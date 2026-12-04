---
title: "init(additionalLayer:asTrackID:)"
path: /documentation/avfoundation/avvideocompositioncoreanimationtool/init(additionallayer:astrackid:)
url: https://developer.apple.com/documentation/avfoundation/avvideocompositioncoreanimationtool/init(additionallayer:astrackid:)
kind: init
module: AVFoundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+"
---

# init(additionalLayer:asTrackID:)

*Initializer*

Adds a Core Animation layer to the video composition.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+

```swift
convenience init(additionalLayer layer: sending CALayer, asTrackID trackID: CMPersistentTrackID)
```

## Parameters

- `layer`: The Core Animation layer to add.
- `trackID`: A track ID to identify the track.

  `trackID` should not match any real trackID in the source.

## Return Value

A new Core Animation tool for the layer.

## Discussion

You use this method to include a Core Animation layer as an individual track input in video composition.

Video composition instructions should reference `trackID` where the rendered animation should be included.

## See Also

### Creating a composition tool

- [`init(postProcessingAsVideoLayer:in:)`](init(postprocessingasvideolayer_in_)~8c5a46.md) — Composes the composited video frame with a Core Animation layer. *(deprecated)*
- [`init(postProcessingAsVideoLayers:in:)`](init(postprocessingasvideolayers_in_)~f254b1.md) — Composes the composited video frames with the Core Animation layer.
- [`init(configuration:)`](init(configuration_)~7890ba.md) — Compose the composited video frames with the Core Animation layer.
- [`AVVideoCompositionCoreAnimationTool.Configuration`](configuration.md) — Configurable properties for initializing a new AVVideoCompositionCoreAnimationTool instance.
