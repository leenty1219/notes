---
title: "layerInstructions"
path: /documentation/avfoundation/avmutablevideocompositioninstruction/layerinstructions
url: https://developer.apple.com/documentation/avfoundation/avmutablevideocompositioninstruction/layerinstructions
kind: property
module: AVFoundation
platforms: "iOS 4.0+ (deprecated 26.0), iPadOS 4.0+ (deprecated 26.0), Mac Catalyst 13.1+ (deprecated 26.0), macOS 10.7+ (deprecated 26.0), tvOS 9.0+ (deprecated 26.0), visionOS 1.0+ (deprecated 26.0)"
---

# layerInstructions

*Instance Property*

Instructions that specify how to layer and compose video frames from source tracks.

**Availability:** iOS 4.0+ (deprecated 26.0), iPadOS 4.0+ (deprecated 26.0), Mac Catalyst 13.1+ (deprecated 26.0), macOS 10.7+ (deprecated 26.0), tvOS 9.0+ (deprecated 26.0), visionOS 1.0+ (deprecated 26.0)

```swift
var layerInstructions: [AVVideoCompositionLayerInstruction] { get set }
```

## Discussion

Tracks are layered in the composition according to the top-to-bottom order of the `layerInstructions` array; the track with trackID of the first instruction in the array will be layered on top, with the track with the trackID of the second instruction immediately underneath, and so on.

If the property value is `nil`, the output is a fill of the background color.

## See Also

### Configuring the instructions

- [`backgroundColor`](backgroundcolor.md) — The background color of the composition. *(deprecated)*
- [`timeRange`](timerange.md) — The time range to which the instruction applies. *(deprecated)*
- [`enablePostProcessing`](enablepostprocessing.md) — A Boolean value that indicates whether the instruction requires post processing. *(deprecated)*
