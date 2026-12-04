---
title: "addOpacityRamp(_:)"
path: /documentation/avfoundation/avvideocompositionlayerinstruction/configuration/addopacityramp(_:)
url: https://developer.apple.com/documentation/avfoundation/avvideocompositionlayerinstruction/configuration/addopacityramp(_:)
kind: method
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+"
---

# addOpacityRamp(_:)

*Instance Method*

Sets an opacity ramp to apply during a specified time range.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+

```swift
mutating func addOpacityRamp(_ ramp: AVVideoCompositionLayerInstruction.OpacityRamp)
```

## See Also

### Configuring the opacity

- [`setOpacity(_:at:)`](setopacity(__at_)~7661c0.md) — Sets the opacity value at a specific time within the time range of the instruction.
- [`opacityRamp(at:)`](opacityramp(at_)~12c891.md) — Obtains the opacity ramp that includes a specified time.
