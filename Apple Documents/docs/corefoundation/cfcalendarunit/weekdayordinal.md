---
title: "weekdayOrdinal"
path: /documentation/corefoundation/cfcalendarunit/weekdayordinal
url: https://developer.apple.com/documentation/corefoundation/cfcalendarunit/weekdayordinal
kind: property
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# weekdayOrdinal

*Type Property*

Specifies the ordinal weekday unit.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
static var weekdayOrdinal: CFCalendarUnit { get }
```

## Discussion

The weekday ordinal unit describes ordinal position within the month unit of the corresponding weekday unit. For example, in the Gregorian calendar a weekday ordinal unit of `2` for a weekday unit `3` indicates “the second Tuesday in the month”.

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
- [`weekday`](weekday.md) — Specifies the weekday unit.
- [`quarter`](quarter.md) — Specifies the quarter-year unit.
- [`weekOfMonth`](weekofmonth.md) — Specifies the original week of a month calendar unit.
- [`weekOfYear`](weekofyear.md) — Specifies the original week of the year calendar unit.
- [`yearForWeekOfYear`](yearforweekofyear.md) — Specifies the relative year for a week within a year calendar unit.
