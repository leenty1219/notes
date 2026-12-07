---
title: "CMClockConvertHostTimeToSystemUnits(_:)"
path: /documentation/coremedia/cmclockconverthosttimetosystemunits(_:)
url: https://developer.apple.com/documentation/coremedia/cmclockconverthosttimetosystemunits(_:)
kind: func
module: Core Media
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMClockConvertHostTimeToSystemUnits(_:)

*Function*

Converts a host time from a core media time structure to the host time’s native units.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
func CMClockConvertHostTimeToSystemUnits(_ hostTime: CMTime) -> UInt64
```

## Parameters

- `hostTime`: The host time to convert.

## Discussion

This function performs a scale conversion, not a clock conversion. It can be more accurate than [`CMTimeConvertScale(_:timescale:method:)`](cmtimeconvertscale(__timescale_method_)~879898.md) because the system units may have a non-integer timescale.

In macOS, this function converts to the units of `mach_absolute_time`.

## See Also

### Accessing and Converting Time

- [`CMClockGetTime(_:)`](cmclockgettime(__)~b0779e.md) — Returns the current time from a clock.
- [`CMClockGetAnchorTime(_:clockTimeOut:referenceClockTimeOut:)`](cmclockgetanchortime(__clocktimeout_referenceclocktimeout_)~bf20c7.md) — Returns the current time from a clock and the matching time from the clock’s reference clock.
- [`CMClockMakeHostTimeFromSystemUnits(_:)`](cmclockmakehosttimefromsystemunits(__)~f52bfb.md) — Converts a host time from native units to a core media time structure.
