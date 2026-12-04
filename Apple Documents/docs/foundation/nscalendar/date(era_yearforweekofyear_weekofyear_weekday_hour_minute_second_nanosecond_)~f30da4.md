---
title: "date(era:yearForWeekOfYear:weekOfYear:weekday:hour:minute:second:nanosecond:)"
path: /documentation/foundation/nscalendar/date(era:yearforweekofyear:weekofyear:weekday:hour:minute:second:nanosecond:)
url: https://developer.apple.com/documentation/foundation/nscalendar/date(era:yearforweekofyear:weekofyear:weekday:hour:minute:second:nanosecond:)
kind: method
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# date(era:yearForWeekOfYear:weekOfYear:weekday:hour:minute:second:nanosecond:)

*Instance Method*

Returns a new date created with the given components base on a week-of-year value.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func date(era eraValue: Int, yearForWeekOfYear yearValue: Int, weekOfYear weekValue: Int, weekday weekdayValue: Int, hour hourValue: Int, minute minuteValue: Int, second secondValue: Int, nanosecond nanosecondValue: Int) -> Date?
```

## Parameters

- `eraValue`: The value for the era component.
- `yearValue`: The value for the year component.
- `weekValue`: The value for the week-of-year component.
- `weekdayValue`: The value to use as the weekday.
- `hourValue`: The value for the hour component.
- `minuteValue`: The value for the minute component.
- `secondValue`: The value for the second component.
- `nanosecondValue`: The value for the nanosecond component.

## Return Value

A new `NSDate` instance created with the given components based on a week-of-year calculation, or `nil` if the components do not correspond to a valid date.

## See Also

### Calculating Dates

- [`date(from:)`](date(from_)~6375df.md) — Returns a date representing the absolute time calculated from given components.
- [`date(byAdding:to:options:)`](date(byadding_to_options_)~98b421.md) — Returns a date representing the absolute time calculated by adding given components to a given date.
- [`date(byAdding:value:to:options:)`](date(byadding_value_to_options_)~29e987.md) — Returns a date representing the absolute time calculated by adding the value of a given component to a given date.
- [`date(bySettingHour:minute:second:of:options:)`](date(bysettinghour_minute_second_of_options_)~c8a4ed.md) — Creates a new date calculated with the given time.
- [`date(bySettingUnit:value:of:options:)`](date(bysettingunit_value_of_options_)~0fd5c3.md) — Returns a new date representing the date calculated by setting a specific component of a given date to a given value, while trying to keep lower components the same.
- [`date(era:year:month:day:hour:minute:second:nanosecond:)`](date(era_year_month_day_hour_minute_second_nanosecond_)~f7d867.md) — Returns a date created with the given components.
- [`nextWeekendStart(_:interval:options:after:)`](nextweekendstart(__interval_options_after_)~deaace.md) — Returns by reference the starting date and time interval range of the next weekend period after a given date.
