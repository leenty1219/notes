---
title: "setOpacity(_:at:)"
path: /documentation/avfoundation/avvideocompositionlayerinstruction/configuration/setopacity(_:at:)
url: https://developer.apple.com/documentation/avfoundation/avvideocompositionlayerinstruction/configuration/setopacity(_:at:)
kind: method
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+"
---

# setOpacity(_:at:)

*Instance Method*

Sets the opacity value at a specific time within the time range of the instruction.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+

```swift
mutating func setOpacity(_ opacity: Float, at time: CMTime)
```

## See Also

### Configuring the opacity

- [`addOpacityRamp(_:)`](addopacityramp(__)~40b867.md) — Sets an opacity ramp to apply during a specified time range.
- [`opacityRamp(at:)`](opacityramp(at_)~12c891.md) — Obtains the opacity ramp that includes a specified time.
