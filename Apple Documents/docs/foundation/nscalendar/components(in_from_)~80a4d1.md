---
title: "components(in:from:)"
path: /documentation/foundation/nscalendar/components(in:from:)
url: https://developer.apple.com/documentation/foundation/nscalendar/components(in:from:)
kind: method
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# components(in:from:)

*Instance Method*

Returns all the date components of a date, as if in a given time zone (instead of the receiving calendar’s time zone).

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func components(in timezone: TimeZone, from date: Date) -> DateComponents
```

## Parameters

- `timezone`: The time zone to use when returning the components. This value overrides the time zone of the receiving `NSCalendar`.
- `date`: The date for which to perform the calculation.

## Return Value

An `NSDateComponents` object containing all the components from the given date, calculated using the given time zone.

## Discussion

If you want “date information in a given time zone” for the purpose to displaying it, you should use [`DateFormatter`](../dateformatter.md) to format the date.

## See Also

### Extracting Components

- [`date(_:matchesComponents:)`](date(__matchescomponents_)~dae327.md) — Returns whether a given date matches all of the given date components.
- [`component(_:from:)`](component(__from_)~0275d3.md) — Returns the specified date component from a given date.
- [`components(_:from:)`](components(__from_)~76f922.md) — Returns the date components representing a given date.
- [`components(_:from:to:options:)`](components(__from_to_options_)-84y5w~3c2ce8.md) — Returns the difference between two supplied dates as date components.
- [`components(_:from:to:options:)`](components(__from_to_options_)-49lo8~089996.md) — Returns the difference between start and end dates given as date components.
- [`getEra(_:year:month:day:from:)`](getera(__year_month_day_from_)~a290c3.md) — Returns by reference the era, year, week of year, and weekday component values for a given date.
- [`getEra(_:yearForWeekOfYear:weekOfYear:weekday:from:)`](getera(__yearforweekofyear_weekofyear_weekday_from_)~3cd5a3.md) — Returns by reference the era, year, week of year, and weekday component values for a given date.
- [`getHour(_:minute:second:nanosecond:from:)`](gethour(__minute_second_nanosecond_from_)~85c48c.md) — Returns by reference the hour, minute, second, and nanosecond component values for a given date.
