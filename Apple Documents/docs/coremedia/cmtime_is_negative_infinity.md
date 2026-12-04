---
title: "CMTIME_IS_NEGATIVE_INFINITY"
path: /documentation/coremedia/cmtime_is_negative_infinity
url: https://developer.apple.com/documentation/coremedia/cmtime_is_negative_infinity
kind: macro
module: Core Media
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CMTIME_IS_NEGATIVE_INFINITY

*Macro*

Returns a Boolean value that indicates whether a time is negative infinity.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```occ
#define CMTIME_IS_NEGATIVE_INFINITY(time)
```

## Return Value

[`true`](../swift/true.md) if the time is negative infinity; otherwise, [`false`](../swift/false.md).

## Discussion

Use this macro instead of testing whether a time is equal to [`negativeInfinity`](cmtime/negativeinfinity.md), because there are many times that represent negative infinity. The system ignores nonflags fields, so they can contain anything.

## See Also

### Inspecting a Time

- [`CMTimeGetSeconds(_:)`](cmtimegetseconds(__)~6d0f73.md) — Returns a representation of the time in seconds.
- [`CMTimeAbsoluteValue(_:)`](cmtimeabsolutevalue(__)~7f3622.md) — Returns the absolute value of a time.
- [`CMTIME_IS_VALID`](cmtime_is_valid.md) — Returns a Boolean value that indicates whether a time is valid.
- [`CMTIME_IS_INVALID`](cmtime_is_invalid.md) — Returns a Boolean value that indicates whether a time is invalid.
- [`CMTIME_IS_POSITIVE_INFINITY`](cmtime_is_positive_infinity.md) — Returns a Boolean value that indicates whether a time is positive infinity.
- [`CMTIME_IS_INDEFINITE`](cmtime_is_indefinite.md) — Returns a Boolean value that indicates whether a time is indefinite.
- [`CMTIME_IS_NUMERIC`](cmtime_is_numeric.md) — Returns a Boolean value that indicates whether a time is numeric.
- [`CMTIME_HAS_BEEN_ROUNDED`](cmtime_has_been_rounded.md) — Returns a Boolean value that indicates whether the system rounded the time.
