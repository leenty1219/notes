---
title: "weekday"
path: /documentation/corefoundation/cfcalendarunit/weekday
url: https://developer.apple.com/documentation/corefoundation/cfcalendarunit/weekday
kind: property
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# weekday

*Type Property*

Specifies the weekday unit.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
static var weekday: CFCalendarUnit { get }
```

## Discussion

The weekday units are the numbers `1`-`N` (where for the Gregorian calendar `N=7` and `1` is Sunday).

## See Also

### Constants

- [`era`](era.md) — Specifies the era unit.
- [`year`](year.md) — Specifies the year unit.
- [`month`](month.md) — Specifies the month unit.
- [`day`](day.md) — Specifies the day unit.
- [`hour`](hour.md) — Specifies the hour unit.
- [`minute`](minute.md) — Specifies the minute unit.
- [`second`](second.md) — Specifies the second unit.
- [`week`](week.md) — Specifies the week unit. *(deprecated)*
- [`weekdayOrdinal`](weekdayordinal.md) — Specifies the ordinal weekday unit.
- [`quarter`](quarter.md) — Specifies the quarter-year unit.
- [`weekOfMonth`](weekofmonth.md) — Specifies the original week of a month calendar unit.
- [`weekOfYear`](weekofyear.md) — Specifies the original week of the year calendar unit.
- [`yearForWeekOfYear`](yearforweekofyear.md) — Specifies the relative year for a week within a year calendar unit.
