---
title: "component(_:from:)"
path: /documentation/foundation/nscalendar/component(_:from:)
url: https://developer.apple.com/documentation/foundation/nscalendar/component(_:from:)
kind: method
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# component(_:from:)

*Instance Method*

Returns the specified date component from a given date.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func component(_ unit: NSCalendar.Unit, from date: Date) -> Int
```

## Parameters

- `unit`: The component to return. For possible values, see [`NSCalendar.Unit`](unit.md).
- `date`: The date for which to perform the calculation.

## Return Value

An `NSInteger` value for the requested component.

## See Also

### Extracting Components

- [`date(_:matchesComponents:)`](date(__matchescomponents_)~dae327.md) — Returns whether a given date matches all of the given date components.
- [`components(_:from:)`](components(__from_)~76f922.md) — Returns the date components representing a given date.
- [`components(_:from:to:options:)`](components(__from_to_options_)-84y5w~3c2ce8.md) — Returns the difference between two supplied dates as date components.
- [`components(_:from:to:options:)`](components(__from_to_options_)-49lo8~089996.md) — Returns the difference between start and end dates given as date components.
- [`components(in:from:)`](components(in_from_)~80a4d1.md) — Returns all the date components of a date, as if in a given time zone (instead of the receiving calendar’s time zone).
- [`getEra(_:year:month:day:from:)`](getera(__year_month_day_from_)~a290c3.md) — Returns by reference the era, year, week of year, and weekday component values for a given date.
- [`getEra(_:yearForWeekOfYear:weekOfYear:weekday:from:)`](getera(__yearforweekofyear_weekofyear_weekday_from_)~3cd5a3.md) — Returns by reference the era, year, week of year, and weekday component values for a given date.
- [`getHour(_:minute:second:nanosecond:from:)`](gethour(__minute_second_nanosecond_from_)~85c48c.md) — Returns by reference the hour, minute, second, and nanosecond component values for a given date.
