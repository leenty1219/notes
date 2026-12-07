---
title: "weekday"
path: /documentation/foundation/nsdatecomponents/weekday
url: https://developer.apple.com/documentation/foundation/nsdatecomponents/weekday
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# weekday

*Instance Property*

The number of the weekdays.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var weekday: Int { get set }
```

## Discussion

Weekday units are the numbers 1 through *n*, where *n* is the number of days in the week. For example, in the Gregorian calendar, *n* is 7 and Sunday is represented by 1.

This value is interpreted in the context of the calendar with which it is used—see [Calendars, Date Components, and Calendar Units](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/DatesAndTimes/Articles/dtCalendars.html#//apple_ref/doc/uid/TP40003470) in [Date and Time Programming Guide](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/DatesAndTimes/DatesAndTimes.html#//apple_ref/doc/uid/10000039i).

## See Also

### Accessing Weeks and Days

- [`weekdayOrdinal`](weekdayordinal.md) — The ordinal number of weekdays.
- [`weekOfMonth`](weekofmonth.md) — The week number of the months.
- [`weekOfYear`](weekofyear.md) — The ISO 8601 week date of the year.
- [`day`](day.md) — The number of days.
- [`week()`](week().md) — Returns the number of weeks. *(deprecated)*
- [`setWeek(_:)`](setweek(__)~f5769b.md) — Sets the number of weeks. *(deprecated)*
