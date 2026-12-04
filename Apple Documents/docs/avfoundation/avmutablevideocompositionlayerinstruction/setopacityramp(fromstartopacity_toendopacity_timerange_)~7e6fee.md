---
title: "setOpacityRamp(fromStartOpacity:toEndOpacity:timeRange:)"
path: /documentation/avfoundation/avmutablevideocompositionlayerinstruction/setopacityramp(fromstartopacity:toendopacity:timerange:)
url: https://developer.apple.com/documentation/avfoundation/avmutablevideocompositionlayerinstruction/setopacityramp(fromstartopacity:toendopacity:timerange:)
kind: method
module: AVFoundation
platforms: "iOS 4.0+ (deprecated 26.0), iPadOS 4.0+ (deprecated 26.0), Mac Catalyst 13.1+ (deprecated 26.0), macOS 10.7+ (deprecated 26.0), tvOS 9.0+ (deprecated 26.0), visionOS 1.0+ (deprecated 26.0)"
---

# setOpacityRamp(fromStartOpacity:toEndOpacity:timeRange:)

*Instance Method*

Sets an opacity ramp to apply during a specified time range.

**Availability:** iOS 4.0+ (deprecated 26.0), iPadOS 4.0+ (deprecated 26.0), Mac Catalyst 13.1+ (deprecated 26.0), macOS 10.7+ (deprecated 26.0), tvOS 9.0+ (deprecated 26.0), visionOS 1.0+ (deprecated 26.0)

```swift
func setOpacityRamp(fromStartOpacity startOpacity: Float, toEndOpacity endOpacity: Float, timeRange: CMTimeRange)
```

## Parameters

- `startOpacity`: The opacity to be applied at the start time of `timeRange`. The value must be between `0.0` and `1.0`.
- `endOpacity`: The opacity to be applied at the end time of `timeRange`. The value must be between `0.0` and `1.0`.
- `timeRange`: The time range over which the value of the opacity is interpolated between `startOpacity` and `endOpacity`.

## Discussion

During an opacity ramp, opacity is computed using a linear interpolation. Before the first time for which an opacity is set, the opacity is held constant at `1.0`; after the last specified time, the opacity is held constant at the last value.

## See Also

### Managing properties

- [`setOpacity(_:at:)`](setopacity(__at_)~7661c0.md) — Sets the opacity value at a specific time within the time range of the instruction. *(deprecated)*
- [`setTransform(_:at:)`](settransform(__at_)~2d760b.md) — Sets the transform value at a time within the time range of the instruction. *(deprecated)*
- [`setTransformRamp(fromStart:toEnd:timeRange:)`](settransformramp(fromstart_toend_timerange_)~4dc67b.md) — Sets a transform ramp to apply during a given time range. *(deprecated)*
