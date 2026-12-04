---
title: "CMTimeSubtract(_:_:)"
path: /documentation/coremedia/cmtimesubtract(_:_:)
url: https://developer.apple.com/documentation/coremedia/cmtimesubtract(_:_:)
kind: func
module: Core Media
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMTimeSubtract(_:_:)

*Function*

Returns the difference between two times.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
func CMTimeSubtract(_ lhs: CMTime, _ rhs: CMTime) -> CMTime
```

## Parameters

- `lhs`: A time value.
- `rhs`: A time value to subtract from the minuend.

## Return Value

A time value that represents the result of the operation.

## Discussion

If the operands have the same timescale, the timescale of the result is the same as the operands’ timescale. If the operands have different timescales, the timescale of the result is the least common multiple of the operands’ timescales. If that LCM timescale is greater than [`kCMTimeMaxTimescale`](kcmtimemaxtimescale.md), the result timescale is [`kCMTimeMaxTimescale`](kcmtimemaxtimescale.md), and the system applies the default rounding when it converts the result to this timescale.

If the value of the result overflows, the system repeatedly halves its timescale until it no longer overflows, and uses the default rounding to convert the result to this timescale. If the result’s value still overflows when its timescale is `1`, the system sets the result’s timescale to positive or negative infinity, depending on the direction of the overflow. If any rounding occurs, or if either operand has its [`hasBeenRounded`](cmtimeflags/hasbeenrounded.md) flag set, the system sets the result’s [`hasBeenRounded`](cmtimeflags/hasbeenrounded.md) flag.

If either operand is invalid, the result is invalid. If the operands are valid, but one is infinite, the result is infinite. If the operands are valid, and both are infinite, the results are as follows:

- +infinity - +infinity == invalid
- -infinity - -infinity == invalid
- +infinity - -infinity == +infinity
- -infinity + +infinity == invalid

If the operands are valid, not infinite, and either or both is [`indefinite`](cmtime/indefinite.md), the result is [`indefinite`](cmtime/indefinite.md).

If the two operands are numeric, but have different nonzero epochs, the result is [`invalid`](cmtime/invalid.md). If both have the same nonzero epoch, the result is epoch zero. You can’t add or subtract times that have different epochs, because the epoch length is unknown. The system considers times in epoch zero to be durations, so you can add them to times in other epochs. You can compare times in different epochs, however, because numerically greater epochs always occur after numerically lesser epochs.

## See Also

### Performing Time Calculations

- [`CMTimeAdd(_:_:)`](cmtimeadd(____)~af2bf3.md) — Returns the sum of two times.
- [`CMTimeMultiply(_:multiplier:)`](cmtimemultiply(__multiplier_)~664bb1.md) — Returns the result of multiplying a time by an integer multiplier.
- [`CMTimeMultiplyByFloat64(_:multiplier:)`](cmtimemultiplybyfloat64(__multiplier_)~71e9e2.md) — Returns the result of multiplying a time by a floating-point multiplier.
- [`CMTimeMultiplyByRatio(_:multiplier:divisor:)`](cmtimemultiplybyratio(__multiplier_divisor_)~595629.md) — Returns the result of multiplying a time by an integer multiplier, and then dividing the result by the divisor.
