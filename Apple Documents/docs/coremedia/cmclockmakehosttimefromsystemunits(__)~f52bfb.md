---
title: "CMClockMakeHostTimeFromSystemUnits(_:)"
path: /documentation/coremedia/cmclockmakehosttimefromsystemunits(_:)
url: https://developer.apple.com/documentation/coremedia/cmclockmakehosttimefromsystemunits(_:)
kind: func
module: Core Media
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMClockMakeHostTimeFromSystemUnits(_:)

*Function*

Converts a host time from native units to a core media time structure.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
func CMClockMakeHostTimeFromSystemUnits(_ hostTime: UInt64) -> CMTime
```

## Parameters

- `hostTime`: The host time, in native units, to convert.

## Discussion

The return value has a large integer timescale (for example, nanoseconds). This function handles situations where the host time’s native units use a non-integer timescale.

In macOS, this function converts from the units of `mach_absolute_time`.

## See Also

### Accessing and Converting Time

- [`CMClockGetTime(_:)`](cmclockgettime(__)~b0779e.md) — Returns the current time from a clock.
- [`CMClockGetAnchorTime(_:clockTimeOut:referenceClockTimeOut:)`](cmclockgetanchortime(__clocktimeout_referenceclocktimeout_)~bf20c7.md) — Returns the current time from a clock and the matching time from the clock’s reference clock.
- [`CMClockConvertHostTimeToSystemUnits(_:)`](cmclockconverthosttimetosystemunits(__)~00ca64.md) — Converts a host time from a core media time structure to the host time’s native units.
