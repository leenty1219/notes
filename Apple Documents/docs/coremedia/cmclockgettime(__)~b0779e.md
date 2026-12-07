---
title: "CMClockGetTime(_:)"
path: /documentation/coremedia/cmclockgettime(_:)
url: https://developer.apple.com/documentation/coremedia/cmclockgettime(_:)
kind: func
module: Core Media
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMClockGetTime(_:)

*Function*

Returns the current time from a clock.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
func CMClockGetTime(_ clock: CMClock) -> CMTime
```

## Parameters

- `clock`: The clock to retrieve the current time from.

## See Also

### Accessing and Converting Time

- [`CMClockGetAnchorTime(_:clockTimeOut:referenceClockTimeOut:)`](cmclockgetanchortime(__clocktimeout_referenceclocktimeout_)~bf20c7.md) — Returns the current time from a clock and the matching time from the clock’s reference clock.
- [`CMClockConvertHostTimeToSystemUnits(_:)`](cmclockconverthosttimetosystemunits(__)~00ca64.md) — Converts a host time from a core media time structure to the host time’s native units.
- [`CMClockMakeHostTimeFromSystemUnits(_:)`](cmclockmakehosttimefromsystemunits(__)~f52bfb.md) — Converts a host time from native units to a core media time structure.
