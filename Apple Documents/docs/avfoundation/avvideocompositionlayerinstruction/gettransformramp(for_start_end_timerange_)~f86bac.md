---
title: "getTransformRamp(for:start:end:timeRange:)"
path: /documentation/avfoundation/avvideocompositionlayerinstruction/gettransformramp(for:start:end:timerange:)
url: https://developer.apple.com/documentation/avfoundation/avvideocompositionlayerinstruction/gettransformramp(for:start:end:timerange:)
kind: method
module: AVFoundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+"
---

# getTransformRamp(for:start:end:timeRange:)

*Instance Method*

Obtains the transform ramp that includes a specified time.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+

```swift
func getTransformRamp(for time: CMTime, start startTransform: UnsafeMutablePointer<CGAffineTransform>?, end endTransform: UnsafeMutablePointer<CGAffineTransform>?, timeRange: UnsafeMutablePointer<CMTimeRange>?) -> Bool
```

## Parameters

- `time`: If a ramp with a time range that contains the specified time has been set, information about the effective ramp for that time is supplied. Otherwise, information about the first ramp that starts after the specified time is supplied.
- `startTransform`: A pointer to a float to receive the starting transform value for the transform ramp.

  This value may be `NULL`.
- `endTransform`: A pointer to a float to receive the ending transform value for the transform ramp.

  This value may be `NULL`.
- `timeRange`: A pointer to a `CMTimeRange` to receive the time range of the transform ramp.

  This value may be `NULL`.

## Return Value

[`true`](../../swift/true.md) if values are returned successfully, otherwise [`false`](../../swift/false.md). [`false`](../../swift/false.md) is returned if `time` is beyond the duration of the last transform ramp that has been set.

## See Also

### Getting opacity, transform, and cropping ramps

- [`cropRectangleRamp(at:)`](croprectangleramp(at_)~b093a3.md) — Obtains the crop rectangle ramp that includes the specified time.
- [`AVVideoCompositionLayerInstruction.CropRectangleRamp`](croprectangleramp.md)
- [`getCropRectangleRamp(for:startCropRectangle:endCropRectangle:timeRange:)`](getcroprectangleramp(for_startcroprectangle_endcroprectangle_timerange_)~37b3e8.md) — Obtains the crop rectangle ramp that includes the specified time.
- [`opacityRamp(at:)`](opacityramp(at_)~12c891.md) — Obtains the opacity ramp that includes a specified time.
- [`AVVideoCompositionLayerInstruction.OpacityRamp`](opacityramp.md)
- [`getOpacityRamp(for:startOpacity:endOpacity:timeRange:)`](getopacityramp(for_startopacity_endopacity_timerange_)~b426e2.md) — Obtains the opacity ramp that includes a specified time.
- [`transformRamp(at:)`](transformramp(at_)~4a5463.md) — Obtains the transform ramp that includes a specified time.
- [`AVVideoCompositionLayerInstruction.TransformRamp`](transformramp.md)
