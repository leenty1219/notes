---
title: "addCropRectangleRamp(_:)"
path: /documentation/avfoundation/avvideocompositionlayerinstruction/configuration/addcroprectangleramp(_:)
url: https://developer.apple.com/documentation/avfoundation/avvideocompositionlayerinstruction/configuration/addcroprectangleramp(_:)
kind: method
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+"
---

# addCropRectangleRamp(_:)

*Instance Method*

Sets a crop rectangle ramp to apply during the specified time range.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+

```swift
mutating func addCropRectangleRamp(_ ramp: AVVideoCompositionLayerInstruction.CropRectangleRamp)
```

## See Also

### Configuring the crop rectangle

- [`setCropRectangle(_:at:)`](setcroprectangle(__at_)~c8ecc3.md) — Sets the crop rectangle value at a time within the time range of the instruction.
- [`cropRectangleRamp(at:)`](croprectangleramp(at_)~b093a3.md) — Obtains the crop rectangle ramp that includes the specified time.
