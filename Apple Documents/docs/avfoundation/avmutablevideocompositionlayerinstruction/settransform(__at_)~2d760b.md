---
title: "setTransform(_:at:)"
path: /documentation/avfoundation/avmutablevideocompositionlayerinstruction/settransform(_:at:)
url: https://developer.apple.com/documentation/avfoundation/avmutablevideocompositionlayerinstruction/settransform(_:at:)
kind: method
module: AVFoundation
platforms: "iOS 4.0+ (deprecated 26.0), iPadOS 4.0+ (deprecated 26.0), Mac Catalyst 13.1+ (deprecated 26.0), macOS 10.7+ (deprecated 26.0), tvOS 9.0+ (deprecated 26.0), visionOS 1.0+ (deprecated 26.0)"
---

# setTransform(_:at:)

*Instance Method*

Sets the transform value at a time within the time range of the instruction.

**Availability:** iOS 4.0+ (deprecated 26.0), iPadOS 4.0+ (deprecated 26.0), Mac Catalyst 13.1+ (deprecated 26.0), macOS 10.7+ (deprecated 26.0), tvOS 9.0+ (deprecated 26.0), visionOS 1.0+ (deprecated 26.0)

```swift
func setTransform(_ transform: CGAffineTransform, at time: CMTime)
```

## Parameters

- `transform`: The transform to be applied at `time`.
- `time`: A time value within the time range of the composition instruction.

## Discussion

Sets a fixed transform to apply from the specified time until the next time at which a transform is set. This is the same as setting a flat ramp for that time range. Before the first specified time for which a transform is set, the affine transform is held constant at the value of [`CGAffineTransformIdentity`](../../coregraphics/cgaffinetransformidentity.md); after the last time for which a transform is set, the affine transform is held constant at that last value.

## See Also

### Managing properties

- [`setOpacity(_:at:)`](setopacity(__at_)~7661c0.md) — Sets the opacity value at a specific time within the time range of the instruction. *(deprecated)*
- [`setOpacityRamp(fromStartOpacity:toEndOpacity:timeRange:)`](setopacityramp(fromstartopacity_toendopacity_timerange_)~7e6fee.md) — Sets an opacity ramp to apply during a specified time range. *(deprecated)*
- [`setTransformRamp(fromStart:toEnd:timeRange:)`](settransformramp(fromstart_toend_timerange_)~4dc67b.md) — Sets a transform ramp to apply during a given time range. *(deprecated)*
