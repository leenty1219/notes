---
title: "date(era:year:month:day:hour:minute:second:nanosecond:)"
path: /documentation/foundation/nscalendar/date(era:year:month:day:hour:minute:second:nanosecond:)
url: https://developer.apple.com/documentation/foundation/nscalendar/date(era:year:month:day:hour:minute:second:nanosecond:)
kind: method
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# date(era:year:month:day:hour:minute:second:nanosecond:)

*Instance Method*

Returns a date created with the given components.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func date(era eraValue: Int, year yearValue: Int, month monthValue: Int, day dayValue: Int, hour hourValue: Int, minute minuteValue: Int, second secondValue: Int, nanosecond nanosecondValue: Int) -> Date?
```

## Parameters

- `eraValue`: The value to set for the era.
- `yearValue`: The value to set for the year.
- `monthValue`: The value to set for the month.
- `dayValue`: The value to set for the day.
- `hourValue`: The value to set for the hour.
- `minuteValue`: The value to set for the minute.
- `secondValue`: The value to set for the second.
- `nanosecondValue`: The value to set for the nanosecond.

## Return Value

A new `NSDate` instance created with the given components, or `nil` if the components do not correspond to a valid date.

## See Also

### Calculating Dates

- [`date(from:)`](date(from_)~6375df.md) — Returns a date representing the absolute time calculated from given components.
- [`date(byAdding:to:options:)`](date(byadding_to_options_)~98b421.md) — Returns a date representing the absolute time calculated by adding given components to a given date.
- [`date(byAdding:value:to:options:)`](date(byadding_value_to_options_)~29e987.md) — Returns a date representing the absolute time calculated by adding the value of a given component to a given date.
- [`date(bySettingHour:minute:second:of:options:)`](date(bysettinghour_minute_second_of_options_)~c8a4ed.md) — Creates a new date calculated with the given time.
- [`date(bySettingUnit:value:of:options:)`](date(bysettingunit_value_of_options_)~0fd5c3.md) — Returns a new date representing the date calculated by setting a specific component of a given date to a given value, while trying to keep lower components the same.
- [`date(era:yearForWeekOfYear:weekOfYear:weekday:hour:minute:second:nanosecond:)`](date(era_yearforweekofyear_weekofyear_weekday_hour_minute_second_nanosecond_)~f30da4.md) — Returns a new date created with the given components base on a week-of-year value.
- [`nextWeekendStart(_:interval:options:after:)`](nextweekendstart(__interval_options_after_)~deaace.md) — Returns by reference the starting date and time interval range of the next weekend period after a given date.
