---
title: "getEra(_:yearForWeekOfYear:weekOfYear:weekday:from:)"
path: /documentation/foundation/nscalendar/getera(_:yearforweekofyear:weekofyear:weekday:from:)
url: https://developer.apple.com/documentation/foundation/nscalendar/getera(_:yearforweekofyear:weekofyear:weekday:from:)
kind: method
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# getEra(_:yearForWeekOfYear:weekOfYear:weekday:from:)

*Instance Method*

Returns by reference the era, year, week of year, and weekday component values for a given date.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func getEra(_ eraValuePointer: UnsafeMutablePointer<Int>?, yearForWeekOfYear yearValuePointer: UnsafeMutablePointer<Int>?, weekOfYear weekValuePointer: UnsafeMutablePointer<Int>?, weekday weekdayValuePointer: UnsafeMutablePointer<Int>?, from date: Date)
```

## Parameters

- `eraValuePointer`: Upon return, contains the era of the given date.
- `yearValuePointer`: Upon return, contains the year of the given date.
- `weekValuePointer`: Upon return, contains the week of the given date.
- `weekdayValuePointer`: Upon return, contains the weekday of the given date.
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
- [`getHour(_:minute:second:nanosecond:from:)`](gethour(__minute_second_nanosecond_from_)~85c48c.md) — Returns by reference the hour, minute, second, and nanosecond component values for a given date.
