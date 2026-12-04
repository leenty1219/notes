---
title: "NSWeekdayCalendarUnit"
path: /documentation/foundation/nscalendar/unit/nsweekdaycalendarunit
url: https://developer.apple.com/documentation/foundation/nscalendar/unit/nsweekdaycalendarunit
kind: property
module: Foundation
platforms: "iOS 2.0+ (deprecated 8.0), iPadOS 2.0+ (deprecated 8.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.4+ (deprecated 10.10), tvOS 9.0+ (deprecated 9.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 2.0)"
---

# NSWeekdayCalendarUnit

*Type Property*

Specifies the weekday unit.

**Availability:** iOS 2.0+ (deprecated 8.0), iPadOS 2.0+ (deprecated 8.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.4+ (deprecated 10.10), tvOS 9.0+ (deprecated 9.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 2.0)

```swift
static var NSWeekdayCalendarUnit: NSCalendar.Unit { get }
```

## Discussion

The corresponding value is an `kCFCalendarUnitSecond`. Equal to `kCFCalendarUnitWeekday`. The weekday units are the numbers 1 through N (where for the Gregorian calendar N=7 and 1 is Sunday).

## See Also

### Deprecated

- [`NSEraCalendarUnit`](nseracalendarunit.md) — Specifies the era unit. *(deprecated)*
- [`NSYearCalendarUnit`](nsyearcalendarunit.md) — Specifies the year unit. *(deprecated)*
- [`NSMonthCalendarUnit`](nsmonthcalendarunit.md) — Specifies the month unit. *(deprecated)*
- [`NSDayCalendarUnit`](nsdaycalendarunit.md) — Specifies the day unit. *(deprecated)*
- [`NSHourCalendarUnit`](nshourcalendarunit.md) — Specifies the hour unit. *(deprecated)*
- [`NSMinuteCalendarUnit`](nsminutecalendarunit.md) — Specifies the minute unit. *(deprecated)*
- [`NSSecondCalendarUnit`](nssecondcalendarunit.md) — Specifies the second unit. *(deprecated)*
- [`NSWeekCalendarUnit`](nsweekcalendarunit.md) — Specifies the week unit. *(deprecated)*
- [`NSWeekdayOrdinalCalendarUnit`](nsweekdayordinalcalendarunit.md) — Specifies the ordinal weekday unit. *(deprecated)*
- [`NSQuarterCalendarUnit`](nsquartercalendarunit.md) — Specifies the quarter unit. *(deprecated)*
- [`NSWeekOfMonthCalendarUnit`](nsweekofmonthcalendarunit.md) — Specifies the original week of a month calendar unit. *(deprecated)*
- [`NSWeekOfYearCalendarUnit`](nsweekofyearcalendarunit.md) — Specifies the original week of the year calendar unit. *(deprecated)*
- [`NSYearForWeekOfYearCalendarUnit`](nsyearforweekofyearcalendarunit.md) — Specifies the year when the calendar is being interpreted as a week-based calendar. *(deprecated)*
- [`NSCalendarCalendarUnit`](nscalendarcalendarunit.md) — Specifies the calendar of the calendar. *(deprecated)*
- [`NSTimeZoneCalendarUnit`](nstimezonecalendarunit.md) — Specifies the time zone of the calendar as an `NSTimeZone`. *(deprecated)*
