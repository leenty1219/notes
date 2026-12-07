---
title: "CFTimeZoneIsDaylightSavingTime(_:_:)"
path: /documentation/corefoundation/cftimezoneisdaylightsavingtime(_:_:)
url: https://developer.apple.com/documentation/corefoundation/cftimezoneisdaylightsavingtime(_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFTimeZoneIsDaylightSavingTime(_:_:)

*Function*

Returns whether or not a time zone is in daylight savings time at a specified date.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFTimeZoneIsDaylightSavingTime(_ tz: CFTimeZone!, _ at: CFAbsoluteTime) -> Bool
```

## Parameters

- `tz`: The time zone to analyze.
- `at`: The date in `tz` to test for daylight savings.

## Return Value

`true` if `tz` is in daylight savings time at `at`, otherwise `false`.

## See Also

### Getting Daylight Savings Time Information

- [`CFTimeZoneGetDaylightSavingTimeOffset(_:_:)`](cftimezonegetdaylightsavingtimeoffset(____)~af107e.md) — Returns the daylight saving time offset for a time zone at a given time.
- [`CFTimeZoneGetNextDaylightSavingTimeTransition(_:_:)`](cftimezonegetnextdaylightsavingtimetransition(____)~c404cb.md) — Returns the time in a given time zone of the next daylight saving time transition after a given time.
