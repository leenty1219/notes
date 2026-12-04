---
title: "transformRamp(at:)"
path: /documentation/avfoundation/avvideocompositionlayerinstruction/configuration/transformramp(at:)
url: https://developer.apple.com/documentation/avfoundation/avvideocompositionlayerinstruction/configuration/transformramp(at:)
kind: method
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+"
---

# transformRamp(at:)

*Instance Method*

Obtains the transform ramp that includes a specified time.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+

```swift
func transformRamp(at time: CMTime) -> AVVideoCompositionLayerInstruction.TransformRamp?
```

## See Also

### Configuring the transform

- [`setTransform(_:at:)`](settransform(__at_)~2d760b.md) — Sets the transform value at a time within the time range of the instruction.
- [`addTransformRamp(_:)`](addtransformramp(__)~b29e31.md) — Sets a transform ramp to apply during a given time range.
