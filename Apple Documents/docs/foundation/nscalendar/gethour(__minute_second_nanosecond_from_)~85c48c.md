---
title: "getHour(_:minute:second:nanosecond:from:)"
path: /documentation/foundation/nscalendar/gethour(_:minute:second:nanosecond:from:)
url: https://developer.apple.com/documentation/foundation/nscalendar/gethour(_:minute:second:nanosecond:from:)
kind: method
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# getHour(_:minute:second:nanosecond:from:)

*Instance Method*

Returns by reference the hour, minute, second, and nanosecond component values for a given date.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func getHour(_ hourValuePointer: UnsafeMutablePointer<Int>?, minute minuteValuePointer: UnsafeMutablePointer<Int>?, second secondValuePointer: UnsafeMutablePointer<Int>?, nanosecond nanosecondValuePointer: UnsafeMutablePointer<Int>?, from date: Date)
```

## Parameters

- `hourValuePointer`: Upon return, contains the hour of the given date.
- `minuteValuePointer`: Upon return, contains the minute of the given date.
- `secondValuePointer`: Upon return, contains the second of the given date.
- `nanosecondValuePointer`: Upon return, contains the nanosecond of the given date.
- `date`: The date for which to perform the calculation.

## Discussion

Pass `NULL` to ignore any individual component parameter.

This is a convenience method for getting the time components of a given date using [`components(_:from:)`](components(__from_)~76f922.md)

## See Also

### Extracting Components

- [`date(_:matchesComponents:)`](date(__matchescomponents_)~dae327.md) — Returns whether a given date matches all of the given date components.
- [`component(_:from:)`](component(__from_)~0275d3.md) — Returns the specified date component from a given date.
- [`components(_:from:)`](components(__from_)~76f922.md) — Returns the date components representing a given date.
- [`components(_:from:to:options:)`](components(__from_to_options_)-84y5w~3c2ce8.md) — Returns the difference between two supplied dates as date components.
- [`components(_:from:to:options:)`](components(__from_to_options_)-49lo8~089996.md) — Returns the difference between start and end dates given as date components.
- [`components(in:from:)`](components(in_from_)~80a4d1.md) — Returns all the date components of a date, as if in a given time zone (instead of the receiving calendar’s time zone).
- [`getEra(_:year:month:day:from:)`](getera(__year_month_day_from_)~a290c3.md) — Returns by reference the era, year, week of year, and weekday component values for a given date.
- [`getEra(_:yearForWeekOfYear:weekOfYear:weekday:from:)`](getera(__yearforweekofyear_weekofyear_weekday_from_)~3cd5a3.md) — Returns by reference the era, year, week of year, and weekday component values for a given date.
