---
title: "week()"
path: /documentation/foundation/nsdatecomponents/week()
url: https://developer.apple.com/documentation/foundation/nsdatecomponents/week()
kind: method
module: Foundation
platforms: "iOS 2.0+ (deprecated 7.0), iPadOS 2.0+ (deprecated 7.0), Mac Catalyst 2.0+ (deprecated 7.0), tvOS 9.0+ (deprecated 9.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 2.0)"
---

# week()

*Instance Method*

Returns the number of weeks.

**Availability:** iOS 2.0+ (deprecated 7.0), iPadOS 2.0+ (deprecated 7.0), Mac Catalyst 2.0+ (deprecated 7.0), tvOS 9.0+ (deprecated 9.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 2.0)

```swift
func week() -> Int
```

## Return Value

The number of week units for the receiver.

## Discussion

This value is interpreted in the context of the calendar with which it is used—see [Calendars, Date Components, and Calendar Units](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/DatesAndTimes/Articles/dtCalendars.html#//apple_ref/doc/uid/TP40003470) in [Date and Time Programming Guide](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/DatesAndTimes/DatesAndTimes.html#//apple_ref/doc/uid/10000039i).

## See Also

### Accessing Weeks and Days

- [`weekday`](weekday.md) — The number of the weekdays.
- [`weekdayOrdinal`](weekdayordinal.md) — The ordinal number of weekdays.
- [`weekOfMonth`](weekofmonth.md) — The week number of the months.
- [`weekOfYear`](weekofyear.md) — The ISO 8601 week date of the year.
- [`day`](day.md) — The number of days.
- [`setWeek(_:)`](setweek(__)~f5769b.md) — Sets the number of weeks. *(deprecated)*
