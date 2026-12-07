---
title: "getCropRectangleRamp(for:startCropRectangle:endCropRectangle:timeRange:)"
path: /documentation/avfoundation/avvideocompositionlayerinstruction/getcroprectangleramp(for:startcroprectangle:endcroprectangle:timerange:)
url: https://developer.apple.com/documentation/avfoundation/avvideocompositionlayerinstruction/getcroprectangleramp(for:startcroprectangle:endcroprectangle:timerange:)
kind: method
module: AVFoundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+"
---

# getCropRectangleRamp(for:startCropRectangle:endCropRectangle:timeRange:)

*Instance Method*

Obtains the crop rectangle ramp that includes the specified time.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+

```swift
func getCropRectangleRamp(for time: CMTime, startCropRectangle: UnsafeMutablePointer<CGRect>?, endCropRectangle: UnsafeMutablePointer<CGRect>?, timeRange: UnsafeMutablePointer<CMTimeRange>?) -> Bool
```

## Parameters

- `time`: If a ramp with a time range that contains the specified time has been set, information about the effective ramp for that time is supplied. Otherwise, information about the first ramp that starts after the specified time is supplied.
- `startCropRectangle`: A pointer to a `CGRect` to receive the starting crop rectangle value for the crop rectangle ramp.

  May be NULL.
- `endCropRectangle`: A pointer to a `CGRect` to receive the ending crop rectangle value for the crop rectangle ramp.

  This value may be `NULL`.
- `timeRange`: A pointer to a `CMTimeRange` to receive the time range of the crop rectangle ramp.

  This value may be `NULL`.

## Return Value

[`false`](../../swift/false.md) will be returned if the specified time is beyond the duration of the last crop rectangle ramp that has been set.

## See Also

### Getting opacity, transform, and cropping ramps

- [`cropRectangleRamp(at:)`](croprectangleramp(at_)~b093a3.md) — Obtains the crop rectangle ramp that includes the specified time.
- [`AVVideoCompositionLayerInstruction.CropRectangleRamp`](croprectangleramp.md)
- [`opacityRamp(at:)`](opacityramp(at_)~12c891.md) — Obtains the opacity ramp that includes a specified time.
- [`AVVideoCompositionLayerInstruction.OpacityRamp`](opacityramp.md)
- [`getOpacityRamp(for:startOpacity:endOpacity:timeRange:)`](getopacityramp(for_startopacity_endopacity_timerange_)~b426e2.md) — Obtains the opacity ramp that includes a specified time.
- [`transformRamp(at:)`](transformramp(at_)~4a5463.md) — Obtains the transform ramp that includes a specified time.
- [`AVVideoCompositionLayerInstruction.TransformRamp`](transformramp.md)
- [`getTransformRamp(for:start:end:timeRange:)`](gettransformramp(for_start_end_timerange_)~f86bac.md) — Obtains the transform ramp that includes a specified time.
