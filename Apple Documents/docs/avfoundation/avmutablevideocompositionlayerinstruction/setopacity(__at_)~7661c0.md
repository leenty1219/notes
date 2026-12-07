---
title: "setOpacity(_:at:)"
path: /documentation/avfoundation/avmutablevideocompositionlayerinstruction/setopacity(_:at:)
url: https://developer.apple.com/documentation/avfoundation/avmutablevideocompositionlayerinstruction/setopacity(_:at:)
kind: method
module: AVFoundation
platforms: "iOS 4.0+ (deprecated 26.0), iPadOS 4.0+ (deprecated 26.0), Mac Catalyst 13.1+ (deprecated 26.0), macOS 10.7+ (deprecated 26.0), tvOS 9.0+ (deprecated 26.0), visionOS 1.0+ (deprecated 26.0)"
---

# setOpacity(_:at:)

*Instance Method*

Sets the opacity value at a specific time within the time range of the instruction.

**Availability:** iOS 4.0+ (deprecated 26.0), iPadOS 4.0+ (deprecated 26.0), Mac Catalyst 13.1+ (deprecated 26.0), macOS 10.7+ (deprecated 26.0), tvOS 9.0+ (deprecated 26.0), visionOS 1.0+ (deprecated 26.0)

```swift
func setOpacity(_ opacity: Float, at time: CMTime)
```

## Parameters

- `opacity`: The opacity to be applied at `time`. The value must be between `0.0` and `1.0`.
- `time`: A time value within the time range of the composition instruction.

## Discussion

Sets a fixed opacity to apply from the specified time until the next time at which an opacity is set; this is the same as setting a flat ramp for that time range. Before the first time for which an opacity is set, the opacity is held constant at `1.0`; after the last specified time, the opacity is held constant at the last value.

## See Also

### Managing properties

- [`setOpacityRamp(fromStartOpacity:toEndOpacity:timeRange:)`](setopacityramp(fromstartopacity_toendopacity_timerange_)~7e6fee.md) — Sets an opacity ramp to apply during a specified time range. *(deprecated)*
- [`setTransform(_:at:)`](settransform(__at_)~2d760b.md) — Sets the transform value at a time within the time range of the instruction. *(deprecated)*
- [`setTransformRamp(fromStart:toEnd:timeRange:)`](settransformramp(fromstart_toend_timerange_)~4dc67b.md) — Sets a transform ramp to apply during a given time range. *(deprecated)*
