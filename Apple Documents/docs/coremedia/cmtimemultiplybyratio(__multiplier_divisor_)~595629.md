---
title: "CMTimeMultiplyByRatio(_:multiplier:divisor:)"
path: /documentation/coremedia/cmtimemultiplybyratio(_:multiplier:divisor:)
url: https://developer.apple.com/documentation/coremedia/cmtimemultiplybyratio(_:multiplier:divisor:)
kind: func
module: Core Media
platforms: "iOS 7.1+, iPadOS 7.1+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMTimeMultiplyByRatio(_:multiplier:divisor:)

*Function*

Returns the result of multiplying a time by an integer multiplier, and then dividing the result by the divisor.

**Availability:** iOS 7.1+, iPadOS 7.1+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
func CMTimeMultiplyByRatio(_ time: CMTime, multiplier: Int32, divisor: Int32) -> CMTime
```

## Parameters

- `time`: A time value to multiple by a ratio.
- `multiplier`: The value by which to multiply.
- `divisor`: The value by which to divide.

## Return Value

A value equal to `(time * multiplier) / divisor`.

## Discussion

This method preserves the exact rational value, unless it causes an overflow. If an overflow occurs, the system chooses a new timescale to minimize the rounding error and applies the default rounding method when converting the result to this timescale. If the result’s value still overflows when its timescale is `1`, the system sets the result to positive or negative infinity, depending on the direction of the overflow.

If rounding occurs for any reason, the system sets the result’s [`hasBeenRounded`](cmtimeflags/hasbeenrounded.md) flag. It also sets this flag if the time argument has its [`hasBeenRounded`](cmtimeflags/hasbeenrounded.md) flag set.

If the time value or timescale is zero, the result is [`invalid`](cmtime/invalid.md). If only the timescale is zero, the result is positive or negative infinity, depending on the signs of the other arguments.

If time is invalid, the result is [`invalid`](cmtime/invalid.md). If time is infinite, the result is similarly infinite. If time is indefinite, the result is indefinite.

## See Also

### Performing Time Calculations

- [`CMTimeAdd(_:_:)`](cmtimeadd(____)~af2bf3.md) — Returns the sum of two times.
- [`CMTimeSubtract(_:_:)`](cmtimesubtract(____)~090d5e.md) — Returns the difference between two times.
- [`CMTimeMultiply(_:multiplier:)`](cmtimemultiply(__multiplier_)~664bb1.md) — Returns the result of multiplying a time by an integer multiplier.
- [`CMTimeMultiplyByFloat64(_:multiplier:)`](cmtimemultiplybyfloat64(__multiplier_)~71e9e2.md) — Returns the result of multiplying a time by a floating-point multiplier.
