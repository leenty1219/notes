---
title: "layerInstructions"
path: /documentation/avfoundation/avvideocompositioninstruction-swift.class/configuration/layerinstructions
url: https://developer.apple.com/documentation/avfoundation/avvideocompositioninstruction-swift.class/configuration/layerinstructions
kind: property
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+"
---

# layerInstructions

*Instance Property*

Instructions that specify how to layer and compose video frames from source tracks.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+

```swift
var layerInstructions: [AVVideoCompositionLayerInstruction] { get set }
```

## See Also

### Inspecting the configuration

- [`backgroundColor`](backgroundcolor.md) — The background color of the composition.
- [`enablePostProcessing`](enablepostprocessing.md) — A Boolean value that indicates whether the composition enables post-processing.
- [`requiredSourceSampleDataTrackIDs`](requiredsourcesampledatatrackids.md) — The identifiers of source sample data tracks that the compositor requires to compose frames for the instruction.
- [`timeRange`](timerange.md) — The time range to which the instruction applies.
