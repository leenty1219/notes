---
title: "weekOfYear"
path: /documentation/foundation/nsdatecomponents/weekofyear
url: https://developer.apple.com/documentation/foundation/nsdatecomponents/weekofyear
kind: property
module: Foundation
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# weekOfYear

*Instance Property*

The ISO 8601 week date of the year.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var weekOfYear: Int { get set }
```

## Discussion

This value is interpreted in the context of the calendar with which it is used—see [Calendars, Date Components, and Calendar Units](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/DatesAndTimes/Articles/dtCalendars.html#//apple_ref/doc/uid/TP40003470) in [Date and Time Programming Guide](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/DatesAndTimes/DatesAndTimes.html#//apple_ref/doc/uid/10000039i).

## See Also

### Related Documentation

- [`yearForWeekOfYear`](yearforweekofyear.md) — The ISO 8601 week-numbering year.

### Accessing Weeks and Days

- [`weekday`](weekday.md) — The number of the weekdays.
- [`weekdayOrdinal`](weekdayordinal.md) — The ordinal number of weekdays.
- [`weekOfMonth`](weekofmonth.md) — The week number of the months.
- [`day`](day.md) — The number of days.
- [`week()`](week().md) — Returns the number of weeks. *(deprecated)*
- [`setWeek(_:)`](setweek(__)~f5769b.md) — Sets the number of weeks. *(deprecated)*
