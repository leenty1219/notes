---
title: "AVVideoCompositionLayerInstruction.TransformRamp"
path: /documentation/avfoundation/avvideocompositionlayerinstruction/transformramp
url: https://developer.apple.com/documentation/avfoundation/avvideocompositionlayerinstruction/transformramp
kind: struct
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+"
---

# AVVideoCompositionLayerInstruction.TransformRamp

*Structure*

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+

```swift
struct TransformRamp
```

## Topics

### Creating a transform ramp

- [`init(timeRange:start:end:)`](transformramp/init(timerange_start_end_)~dc5fca.md)

### Inspecting the transform ramp

- [`end`](transformramp/end.md)
- [`start`](transformramp/start.md)
- [`timeRange`](transformramp/timerange.md)

## Relationships

### Conforms To

- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Getting opacity, transform, and cropping ramps

- [`cropRectangleRamp(at:)`](croprectangleramp(at_)~b093a3.md) — Obtains the crop rectangle ramp that includes the specified time.
- [`AVVideoCompositionLayerInstruction.CropRectangleRamp`](croprectangleramp.md)
- [`getCropRectangleRamp(for:startCropRectangle:endCropRectangle:timeRange:)`](getcroprectangleramp(for_startcroprectangle_endcroprectangle_timerange_)~37b3e8.md) — Obtains the crop rectangle ramp that includes the specified time.
- [`opacityRamp(at:)`](opacityramp(at_)~12c891.md) — Obtains the opacity ramp that includes a specified time.
- [`AVVideoCompositionLayerInstruction.OpacityRamp`](opacityramp.md)
- [`getOpacityRamp(for:startOpacity:endOpacity:timeRange:)`](getopacityramp(for_startopacity_endopacity_timerange_)~b426e2.md) — Obtains the opacity ramp that includes a specified time.
- [`transformRamp(at:)`](transformramp(at_)~4a5463.md) — Obtains the transform ramp that includes a specified time.
- [`getTransformRamp(for:start:end:timeRange:)`](gettransformramp(for_start_end_timerange_)~f86bac.md) — Obtains the transform ramp that includes a specified time.
