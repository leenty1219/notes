---
title: "CMTimeGetSeconds(_:)"
path: /documentation/coremedia/cmtimegetseconds(_:)
url: https://developer.apple.com/documentation/coremedia/cmtimegetseconds(_:)
kind: func
module: Core Media
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMTimeGetSeconds(_:)

*Function*

Returns a representation of the time in seconds.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
func CMTimeGetSeconds(_ time: CMTime) -> Float64
```

## Parameters

- `time`: A time value for which to retrieve seconds.

## Return Value

The time in seconds.

## Discussion

If the time is [`invalid`](cmtime/invalid.md) or [`indefinite`](cmtime/indefinite.md), the result is [`nan`](../swift/double/nan.md).

If the time is infinite, the result is positive or negative infinity.

If the time is numeric, it ignores the epoch, and returns the result of `time.value / time.timescale`. It performs the division in `Float64`, so the fraction isn’t lost in the returned result.

## See Also

### Inspecting a Time

- [`CMTimeAbsoluteValue(_:)`](cmtimeabsolutevalue(__)~7f3622.md) — Returns the absolute value of a time.
- [`CMTIME_IS_VALID(_:)`](cmtime_is_valid(__)~45ef57.md) — Returns a Boolean value that indicates whether a given time is valid.
- [`CMTIME_IS_INVALID(_:)`](cmtime_is_invalid(__)~449df4.md) — Returns a Boolean value that indicates whether a given time is invalid.
- [`CMTIME_IS_POSITIVEINFINITY(_:)`](cmtime_is_positiveinfinity(__)~1eb6af.md) — Returns a Boolean value that indicates whether a given time is positive infinity.
- [`CMTIME_IS_NEGATIVEINFINITY(_:)`](cmtime_is_negativeinfinity(__)~2b9f17.md) — Returns a Boolean value that indicates whether a given time is negative infinity.
- [`CMTIME_IS_INDEFINITE(_:)`](cmtime_is_indefinite(__)~98a315.md) — Returns a Boolean value that indicates whether a given time is indefinite.
- [`CMTIME_IS_NUMERIC(_:)`](cmtime_is_numeric(__)~698113.md) — Returns a Boolean value that indicates whether a given time is numeric.
- [`CMTIME_HAS_BEEN_ROUNDED(_:)`](cmtime_has_been_rounded(__)~4b98d0.md) — Returns a Boolean value that indicates whether the system rounded the time value.
