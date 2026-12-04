---
title: "CMClockGetAnchorTime(_:clockTimeOut:referenceClockTimeOut:)"
path: /documentation/coremedia/cmclockgetanchortime(_:clocktimeout:referenceclocktimeout:)
url: https://developer.apple.com/documentation/coremedia/cmclockgetanchortime(_:clocktimeout:referenceclocktimeout:)
kind: func
module: Core Media
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMClockGetAnchorTime(_:clockTimeOut:referenceClockTimeOut:)

*Function*

Returns the current time from a clock and the matching time from the clock’s reference clock.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
func CMClockGetAnchorTime(_ clock: CMClock, clockTimeOut: UnsafeMutablePointer<CMTime>, referenceClockTimeOut: UnsafeMutablePointer<CMTime>) -> OSStatus
```

## Parameters

- `clock`: The clock to retrieve the current time from.
- `clockTimeOut`: On output, points to the current time.
- `referenceClockTimeOut`: On output, points to the reference clock time.

## Discussion

To make practical use of this, you may need to know what the clock’s reference clock is.

## See Also

### Accessing and Converting Time

- [`CMClockGetTime(_:)`](cmclockgettime(__)~b0779e.md) — Returns the current time from a clock.
- [`CMClockConvertHostTimeToSystemUnits(_:)`](cmclockconverthosttimetosystemunits(__)~00ca64.md) — Converts a host time from a core media time structure to the host time’s native units.
- [`CMClockMakeHostTimeFromSystemUnits(_:)`](cmclockmakehosttimefromsystemunits(__)~f52bfb.md) — Converts a host time from native units to a core media time structure.
