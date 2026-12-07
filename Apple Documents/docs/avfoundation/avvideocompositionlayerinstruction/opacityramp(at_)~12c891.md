---
title: "opacityRamp(at:)"
path: /documentation/avfoundation/avvideocompositionlayerinstruction/opacityramp(at:)
url: https://developer.apple.com/documentation/avfoundation/avvideocompositionlayerinstruction/opacityramp(at:)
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

### Getting opacity, transform, and cropping ramps

- [`cropRectangleRamp(at:)`](croprectangleramp(at_)~b093a3.md) — Obtains the crop rectangle ramp that includes the specified time.
- [`AVVideoCompositionLayerInstruction.CropRectangleRamp`](croprectangleramp.md)
- [`getCropRectangleRamp(for:startCropRectangle:endCropRectangle:timeRange:)`](getcroprectangleramp(for_startcroprectangle_endcroprectangle_timerange_)~37b3e8.md) — Obtains the crop rectangle ramp that includes the specified time.
- [`AVVideoCompositionLayerInstruction.OpacityRamp`](opacityramp.md)
- [`getOpacityRamp(for:startOpacity:endOpacity:timeRange:)`](getopacityramp(for_startopacity_endopacity_timerange_)~b426e2.md) — Obtains the opacity ramp that includes a specified time.
- [`transformRamp(at:)`](transformramp(at_)~4a5463.md) — Obtains the transform ramp that includes a specified time.
- [`AVVideoCompositionLayerInstruction.TransformRamp`](transformramp.md)
- [`getTransformRamp(for:start:end:timeRange:)`](gettransformramp(for_start_end_timerange_)~f86bac.md) — Obtains the transform ramp that includes a specified time.
