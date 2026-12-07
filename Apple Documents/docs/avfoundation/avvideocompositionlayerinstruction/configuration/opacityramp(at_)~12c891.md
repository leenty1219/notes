---
title: "opacityRamp(at:)"
path: /documentation/avfoundation/avvideocompositionlayerinstruction/configuration/opacityramp(at:)
url: https://developer.apple.com/documentation/avfoundation/avvideocompositionlayerinstruction/configuration/opacityramp(at:)
kind: method
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+"
---

# opacityRamp(at:)

*Instance Method*

Obtains the opacity ramp that includes a specified time.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+

```swift
func opacityRamp(at time: CMTime) -> AVVideoCompositionLayerInstruction.OpacityRamp?
```

## See Also

### Configuring the opacity

- [`setOpacity(_:at:)`](setopacity(__at_)~7661c0.md) — Sets the opacity value at a specific time within the time range of the instruction.
- [`addOpacityRamp(_:)`](addopacityramp(__)~40b867.md) — Sets an opacity ramp to apply during a specified time range.
