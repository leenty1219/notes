---
title: "getOpacityRamp(for:startOpacity:endOpacity:timeRange:)"
path: /documentation/avfoundation/avvideocompositionlayerinstruction/getopacityramp(for:startopacity:endopacity:timerange:)
url: https://developer.apple.com/documentation/avfoundation/avvideocompositionlayerinstruction/getopacityramp(for:startopacity:endopacity:timerange:)
kind: method
module: AVFoundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+"
---

# getOpacityRamp(for:startOpacity:endOpacity:timeRange:)

*Instance Method*

Obtains the opacity ramp that includes a specified time.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+

```swift
func getOpacityRamp(for time: CMTime, startOpacity: UnsafeMutablePointer<Float>?, endOpacity: UnsafeMutablePointer<Float>?, timeRange: UnsafeMutablePointer<CMTimeRange>?) -> Bool
```

## Parameters

- `time`: If a ramp with a time range that contains the specified time has been set, information about the effective ramp for that time is supplied. Otherwise, information about the first ramp that starts after the specified time is supplied.
- `startOpacity`: A pointer to a float to receive the starting opacity value for the opacity ramp.

  This value may be `NULL`.
- `endOpacity`: A pointer to a float to receive the ending opacity value for the opacity ramp.

  This value may be `NULL`.
- `timeRange`: A pointer to a `CMTimeRange` to receive the time range of the opacity ramp.

  This value may be `NULL`.

## Return Value

[`true`](../../swift/true.md) if values are returned successfully, otherwise [`false`](../../swift/false.md). [`false`](../../swift/false.md) is returned if `time` is beyond the duration of the last opacity ramp that has been set.

## See Also

### Getting opacity, transform, and cropping ramps

- [`cropRectangleRamp(at:)`](croprectangleramp(at_)~b093a3.md) — Obtains the crop rectangle ramp that includes the specified time.
- [`AVVideoCompositionLayerInstruction.CropRectangleRamp`](croprectangleramp.md)
- [`getCropRectangleRamp(for:startCropRectangle:endCropRectangle:timeRange:)`](getcroprectangleramp(for_startcroprectangle_endcroprectangle_timerange_)~37b3e8.md) — Obtains the crop rectangle ramp that includes the specified time.
- [`opacityRamp(at:)`](opacityramp(at_)~12c891.md) — Obtains the opacity ramp that includes a specified time.
- [`AVVideoCompositionLayerInstruction.OpacityRamp`](opacityramp.md)
- [`transformRamp(at:)`](transformramp(at_)~4a5463.md) — Obtains the transform ramp that includes a specified time.
- [`AVVideoCompositionLayerInstruction.TransformRamp`](transformramp.md)
- [`getTransformRamp(for:start:end:timeRange:)`](gettransformramp(for_start_end_timerange_)~f86bac.md) — Obtains the transform ramp that includes a specified time.
