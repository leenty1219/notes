---
title: "CMTIME_IS_POSITIVEINFINITY(_:)"
path: /documentation/coremedia/cmtime_is_positiveinfinity(_:)
url: https://developer.apple.com/documentation/coremedia/cmtime_is_positiveinfinity(_:)
kind: func
module: Core Media
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 4.0+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMTIME_IS_POSITIVEINFINITY(_:)

*Function*

Returns a Boolean value that indicates whether a given time is positive infinity.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 4.0+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
func CMTIME_IS_POSITIVEINFINITY(_ time: CMTime) -> Bool
```

## Parameters

- `time`: A time value to test.

## Return Value

[`true`](../swift/true.md) if the time represents positive infinity; otherwise, [`false`](../swift/false.md).

## Discussion

Use this macro instead of testing if a time is equal to [`positiveInfinity`](cmtime/positiveinfinity.md), because there are many times that represent positive infinity. This is because the system ignores nonflags fields, so they can contain anything.

## See Also

### Inspecting a Time

- [`CMTimeGetSeconds(_:)`](cmtimegetseconds(__)~6d0f73.md) — Returns a representation of the time in seconds.
- [`CMTimeAbsoluteValue(_:)`](cmtimeabsolutevalue(__)~7f3622.md) — Returns the absolute value of a time.
- [`CMTIME_IS_VALID(_:)`](cmtime_is_valid(__)~45ef57.md) — Returns a Boolean value that indicates whether a given time is valid.
- [`CMTIME_IS_INVALID(_:)`](cmtime_is_invalid(__)~449df4.md) — Returns a Boolean value that indicates whether a given time is invalid.
- [`CMTIME_IS_NEGATIVEINFINITY(_:)`](cmtime_is_negativeinfinity(__)~2b9f17.md) — Returns a Boolean value that indicates whether a given time is negative infinity.
- [`CMTIME_IS_INDEFINITE(_:)`](cmtime_is_indefinite(__)~98a315.md) — Returns a Boolean value that indicates whether a given time is indefinite.
- [`CMTIME_IS_NUMERIC(_:)`](cmtime_is_numeric(__)~698113.md) — Returns a Boolean value that indicates whether a given time is numeric.
- [`CMTIME_HAS_BEEN_ROUNDED(_:)`](cmtime_has_been_rounded(__)~4b98d0.md) — Returns a Boolean value that indicates whether the system rounded the time value.
