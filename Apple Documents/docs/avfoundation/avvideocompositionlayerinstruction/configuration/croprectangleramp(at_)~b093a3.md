---
title: "cropRectangleRamp(at:)"
path: /documentation/avfoundation/avvideocompositionlayerinstruction/configuration/croprectangleramp(at:)
url: https://developer.apple.com/documentation/avfoundation/avvideocompositionlayerinstruction/configuration/croprectangleramp(at:)
kind: method
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+"
---

# cropRectangleRamp(at:)

*Instance Method*

Obtains the crop rectangle ramp that includes the specified time.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+

```swift
func cropRectangleRamp(at time: CMTime) -> AVVideoCompositionLayerInstruction.CropRectangleRamp?
```

## See Also

### Configuring the crop rectangle

- [`setCropRectangle(_:at:)`](setcroprectangle(__at_)~c8ecc3.md) — Sets the crop rectangle value at a time within the time range of the instruction.
- [`addCropRectangleRamp(_:)`](addcroprectangleramp(__)~33b291.md) — Sets a crop rectangle ramp to apply during the specified time range.
