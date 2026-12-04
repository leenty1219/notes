---
title: "setTransformRamp(fromStart:toEnd:timeRange:)"
path: /documentation/avfoundation/avmutablevideocompositionlayerinstruction/settransformramp(fromstart:toend:timerange:)
url: https://developer.apple.com/documentation/avfoundation/avmutablevideocompositionlayerinstruction/settransformramp(fromstart:toend:timerange:)
kind: method
module: AVFoundation
platforms: "iOS 4.0+ (deprecated 26.0), iPadOS 4.0+ (deprecated 26.0), Mac Catalyst 13.1+ (deprecated 26.0), macOS 10.7+ (deprecated 26.0), tvOS 9.0+ (deprecated 26.0), visionOS 1.0+ (deprecated 26.0)"
---

# setTransformRamp(fromStart:toEnd:timeRange:)

*Instance Method*

Sets a transform ramp to apply during a given time range.

**Availability:** iOS 4.0+ (deprecated 26.0), iPadOS 4.0+ (deprecated 26.0), Mac Catalyst 13.1+ (deprecated 26.0), macOS 10.7+ (deprecated 26.0), tvOS 9.0+ (deprecated 26.0), visionOS 1.0+ (deprecated 26.0)

```swift
func setTransformRamp(fromStart startTransform: CGAffineTransform, toEnd endTransform: CGAffineTransform, timeRange: CMTimeRange)
```

## Parameters

- `startTransform`: The transform to be applied at the starting time of `timeRange`.
- `endTransform`: The transform to be applied at the end time of `timeRange`.
- `timeRange`: The time range over which the value of the transform is interpolated between `startTransform` and `endTransform`.

## Discussion

During a transform ramp, the affine transform is interpolated between the values set at the ramp’s start time and end time. Before the first specified time for which a transform is set, the affine transform is held constant at the value of [`CGAffineTransformIdentity`](../../coregraphics/cgaffinetransformidentity.md); after the last time for which a transform is set, the affine transform is held constant at that last value.

## See Also

### Managing properties

- [`setOpacity(_:at:)`](setopacity(__at_)~7661c0.md) — Sets the opacity value at a specific time within the time range of the instruction. *(deprecated)*
- [`setOpacityRamp(fromStartOpacity:toEndOpacity:timeRange:)`](setopacityramp(fromstartopacity_toendopacity_timerange_)~7e6fee.md) — Sets an opacity ramp to apply during a specified time range. *(deprecated)*
- [`setTransform(_:at:)`](settransform(__at_)~2d760b.md) — Sets the transform value at a time within the time range of the instruction. *(deprecated)*
