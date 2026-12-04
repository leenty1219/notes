---
title: "setTransform(_:at:)"
path: /documentation/avfoundation/avvideocompositionlayerinstruction/configuration/settransform(_:at:)
url: https://developer.apple.com/documentation/avfoundation/avvideocompositionlayerinstruction/configuration/settransform(_:at:)
kind: method
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+"
---

# setTransform(_:at:)

*Instance Method*

Sets the transform value at a time within the time range of the instruction.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+

```swift
mutating func setTransform(_ transform: CGAffineTransform, at time: CMTime)
```

## See Also

### Configuring the transform

- [`addTransformRamp(_:)`](addtransformramp(__)~b29e31.md) — Sets a transform ramp to apply during a given time range.
- [`transformRamp(at:)`](transformramp(at_)~4a5463.md) — Obtains the transform ramp that includes a specified time.
