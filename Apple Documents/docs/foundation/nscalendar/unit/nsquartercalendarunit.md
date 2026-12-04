---
title: "NSQuarterCalendarUnit"
path: /documentation/foundation/nscalendar/unit/nsquartercalendarunit
url: https://developer.apple.com/documentation/foundation/nscalendar/unit/nsquartercalendarunit
kind: property
module: Foundation
platforms: "iOS 4.0+ (deprecated 8.0), iPadOS 4.0+ (deprecated 8.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.6+ (deprecated 10.10), tvOS 9.0+ (deprecated 9.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 2.0)"
---

# NSQuarterCalendarUnit

*Type Property*

Specifies the quarter unit.

**Availability:** iOS 4.0+ (deprecated 8.0), iPadOS 4.0+ (deprecated 8.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.6+ (deprecated 10.10), tvOS 9.0+ (deprecated 9.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 2.0)

```swift
static var NSQuarterCalendarUnit: NSCalendar.Unit { get }
```

## Discussion

In macOS 10.6 and earlier this was defined as equal to [`quarter`](../../../corefoundation/cfcalendarunit/quarter.md). In macOS 10.7 and later it is defined as `(1 << 20)`.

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
- [`NSWeekdayCalendarUnit`](nsweekdaycalendarunit.md) — Specifies the weekday unit. *(deprecated)*
- [`NSWeekdayOrdinalCalendarUnit`](nsweekdayordinalcalendarunit.md) — Specifies the ordinal weekday unit. *(deprecated)*
- [`NSWeekOfMonthCalendarUnit`](nsweekofmonthcalendarunit.md) — Specifies the original week of a month calendar unit. *(deprecated)*
- [`NSWeekOfYearCalendarUnit`](nsweekofyearcalendarunit.md) — Specifies the original week of the year calendar unit. *(deprecated)*
- [`NSYearForWeekOfYearCalendarUnit`](nsyearforweekofyearcalendarunit.md) — Specifies the year when the calendar is being interpreted as a week-based calendar. *(deprecated)*
- [`NSCalendarCalendarUnit`](nscalendarcalendarunit.md) — Specifies the calendar of the calendar. *(deprecated)*
- [`NSTimeZoneCalendarUnit`](nstimezonecalendarunit.md) — Specifies the time zone of the calendar as an `NSTimeZone`. *(deprecated)*
