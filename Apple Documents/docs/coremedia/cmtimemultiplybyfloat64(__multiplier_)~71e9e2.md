---
title: "CMTimeMultiplyByFloat64(_:multiplier:)"
path: /documentation/coremedia/cmtimemultiplybyfloat64(_:multiplier:)
url: https://developer.apple.com/documentation/coremedia/cmtimemultiplybyfloat64(_:multiplier:)
kind: func
module: Core Media
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMTimeMultiplyByFloat64(_:multiplier:)

*Function*

Returns the result of multiplying a time by a floating-point multiplier.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
func CMTimeMultiplyByFloat64(_ time: CMTime, multiplier: Float64) -> CMTime
```

## Parameters

- `time`: A time value to multiply.
- `multiplier`: A 64-bit floating-point multiplier value.

## Return Value

A time structure that represents the product of the multiplied time.

## Discussion

The result has the same timescale as the passed time argument. If the result’s timescale is less than `65536`, the system repeatedly doubles it until it’s at least that value. If the result overflows, the system repeatedly halves the result until no overflow occurs. The system applies the default rounding method when converting the result to this timescale. If the result’s value still overflows when its timescale is `1`, then the result is positive or negative infinity, depending on the direction of the overflow. If rounding occurs for any reason, the system sets the result’s [`hasBeenRounded`](cmtimeflags/hasbeenrounded.md) flag. It also sets this flag if the time argument has [`hasBeenRounded`](cmtimeflags/hasbeenrounded.md) set. If the `time` operand is invalid, the result is invalid. If the time operand is valid but infinite, the result is infinite and of an appropriate sign, based on the signs of both operands. If the time operand is valid, but indefinite, the result is indefinite.

## See Also

### Performing Time Calculations

- [`CMTimeAdd(_:_:)`](cmtimeadd(____)~af2bf3.md) — Returns the sum of two times.
- [`CMTimeSubtract(_:_:)`](cmtimesubtract(____)~090d5e.md) — Returns the difference between two times.
- [`CMTimeMultiply(_:multiplier:)`](cmtimemultiply(__multiplier_)~664bb1.md) — Returns the result of multiplying a time by an integer multiplier.
- [`CMTimeMultiplyByRatio(_:multiplier:divisor:)`](cmtimemultiplybyratio(__multiplier_divisor_)~595629.md) — Returns the result of multiplying a time by an integer multiplier, and then dividing the result by the divisor.
