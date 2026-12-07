---
title: "addTransformRamp(_:)"
path: /documentation/avfoundation/avvideocompositionlayerinstruction/configuration/addtransformramp(_:)
url: https://developer.apple.com/documentation/avfoundation/avvideocompositionlayerinstruction/configuration/addtransformramp(_:)
kind: method
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+"
---

# addTransformRamp(_:)

*Instance Method*

Sets a transform ramp to apply during a given time range.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+

```swift
mutating func addTransformRamp(_ ramp: AVVideoCompositionLayerInstruction.TransformRamp)
```

## See Also

### Configuring the transform

- [`setTransform(_:at:)`](settransform(__at_)~2d760b.md) — Sets the transform value at a time within the time range of the instruction.
- [`transformRamp(at:)`](transformramp(at_)~4a5463.md) — Obtains the transform ramp that includes a specified time.
