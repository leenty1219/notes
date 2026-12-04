---
title: "cropRectangleRamp(at:)"
path: /documentation/avfoundation/avvideocompositionlayerinstruction/croprectangleramp(at:)
url: https://developer.apple.com/documentation/avfoundation/avvideocompositionlayerinstruction/croprectangleramp(at:)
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

### Getting opacity, transform, and cropping ramps

- [`AVVideoCompositionLayerInstruction.CropRectangleRamp`](croprectangleramp.md)
- [`getCropRectangleRamp(for:startCropRectangle:endCropRectangle:timeRange:)`](getcroprectangleramp(for_startcroprectangle_endcroprectangle_timerange_)~37b3e8.md) — Obtains the crop rectangle ramp that includes the specified time.
- [`opacityRamp(at:)`](opacityramp(at_)~12c891.md) — Obtains the opacity ramp that includes a specified time.
- [`AVVideoCompositionLayerInstruction.OpacityRamp`](opacityramp.md)
- [`getOpacityRamp(for:startOpacity:endOpacity:timeRange:)`](getopacityramp(for_startopacity_endopacity_timerange_)~b426e2.md) — Obtains the opacity ramp that includes a specified time.
- [`transformRamp(at:)`](transformramp(at_)~4a5463.md) — Obtains the transform ramp that includes a specified time.
- [`AVVideoCompositionLayerInstruction.TransformRamp`](transformramp.md)
- [`getTransformRamp(for:start:end:timeRange:)`](gettransformramp(for_start_end_timerange_)~f86bac.md) — Obtains the transform ramp that includes a specified time.
