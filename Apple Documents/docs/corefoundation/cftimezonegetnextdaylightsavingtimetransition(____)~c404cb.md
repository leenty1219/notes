---
title: "CFTimeZoneGetNextDaylightSavingTimeTransition(_:_:)"
path: /documentation/corefoundation/cftimezonegetnextdaylightsavingtimetransition(_:_:)
url: https://developer.apple.com/documentation/corefoundation/cftimezonegetnextdaylightsavingtimetransition(_:_:)
kind: func
module: Core Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CFTimeZoneGetNextDaylightSavingTimeTransition(_:_:)

*Function*

Returns the time in a given time zone of the next daylight saving time transition after a given time.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func CFTimeZoneGetNextDaylightSavingTimeTransition(_ tz: CFTimeZone!, _ at: CFAbsoluteTime) -> CFAbsoluteTime
```

## Parameters

- `tz`: The time zone to analyze.
- `at`: A time in `tz`.

## Return Value

The time in `tz` of the next daylight saving time transition after `at`.

## See Also

### Getting Daylight Savings Time Information

- [`CFTimeZoneIsDaylightSavingTime(_:_:)`](cftimezoneisdaylightsavingtime(____)~22028b.md) — Returns whether or not a time zone is in daylight savings time at a specified date.
- [`CFTimeZoneGetDaylightSavingTimeOffset(_:_:)`](cftimezonegetdaylightsavingtimeoffset(____)~af107e.md) — Returns the daylight saving time offset for a time zone at a given time.
