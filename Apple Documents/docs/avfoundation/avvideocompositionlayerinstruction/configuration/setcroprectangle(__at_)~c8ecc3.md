---
title: "setCropRectangle(_:at:)"
path: /documentation/avfoundation/avvideocompositionlayerinstruction/configuration/setcroprectangle(_:at:)
url: https://developer.apple.com/documentation/avfoundation/avvideocompositionlayerinstruction/configuration/setcroprectangle(_:at:)
kind: method
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+"
---

# setCropRectangle(_:at:)

*Instance Method*

Sets the crop rectangle value at a time within the time range of the instruction.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+

```swift
mutating func setCropRectangle(_ rect: CGRect, at time: CMTime)
```

## See Also

### Configuring the crop rectangle

- [`addCropRectangleRamp(_:)`](addcroprectangleramp(__)~33b291.md) — Sets a crop rectangle ramp to apply during the specified time range.
- [`cropRectangleRamp(at:)`](croprectangleramp(at_)~b093a3.md) — Obtains the crop rectangle ramp that includes the specified time.
