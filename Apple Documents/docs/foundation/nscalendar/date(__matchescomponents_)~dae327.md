---
title: "date(_:matchesComponents:)"
path: /documentation/foundation/nscalendar/date(_:matchescomponents:)
url: https://developer.apple.com/documentation/foundation/nscalendar/date(_:matchescomponents:)
kind: method
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# date(_:matchesComponents:)

*Instance Method*

Returns whether a given date matches all of the given date components.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func date(_ date: Date, matchesComponents components: DateComponents) -> Bool
```

## Parameters

- `date`: The date for which to perform the calculation.
- `components`: The date components to match.

## Return Value

[`true`](../../swift/true.md) if the given date matches the given components, otherwise [`false`](../../swift/false.md).

## Discussion

This method is useful for determining whether dates calculated by methods like  [`nextDate(after:matching:value:options:)`](nextdate(after_matching_value_options_)~b63ded.md) or [`enumerateDates(startingAfter:matching:options:using:)`](enumeratedates(startingafter_matching_options_using_)~60b815.md) are exact, or required an adjustment due to a nonexistent time.

## See Also

### Related Documentation

- [`nextDate(after:matching:value:options:)`](nextdate(after_matching_value_options_)~b63ded.md) — Returns the next date after a given date matching the given calendar unit value.
- [`enumerateDates(startingAfter:matching:options:using:)`](enumeratedates(startingafter_matching_options_using_)~60b815.md) — Computes the dates that match (or most closely match) a given set of components, and calls the block once for each of them, until the enumeration is stopped.

### Extracting Components

- [`component(_:from:)`](component(__from_)~0275d3.md) — Returns the specified date component from a given date.
- [`components(_:from:)`](components(__from_)~76f922.md) — Returns the date components representing a given date.
- [`components(_:from:to:options:)`](components(__from_to_options_)-84y5w~3c2ce8.md) — Returns the difference between two supplied dates as date components.
- [`components(_:from:to:options:)`](components(__from_to_options_)-49lo8~089996.md) — Returns the difference between start and end dates given as date components.
- [`components(in:from:)`](components(in_from_)~80a4d1.md) — Returns all the date components of a date, as if in a given time zone (instead of the receiving calendar’s time zone).
- [`getEra(_:year:month:day:from:)`](getera(__year_month_day_from_)~a290c3.md) — Returns by reference the era, year, week of year, and weekday component values for a given date.
- [`getEra(_:yearForWeekOfYear:weekOfYear:weekday:from:)`](getera(__yearforweekofyear_weekofyear_weekday_from_)~3cd5a3.md) — Returns by reference the era, year, week of year, and weekday component values for a given date.
- [`getHour(_:minute:second:nanosecond:from:)`](gethour(__minute_second_nanosecond_from_)~85c48c.md) — Returns by reference the hour, minute, second, and nanosecond component values for a given date.
