---
title: "date(bySettingUnit:value:of:options:)"
path: /documentation/foundation/nscalendar/date(bysettingunit:value:of:options:)
url: https://developer.apple.com/documentation/foundation/nscalendar/date(bysettingunit:value:of:options:)
kind: method
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# date(bySettingUnit:value:of:options:)

*Instance Method*

Returns a new date representing the date calculated by setting a specific component of a given date to a given value, while trying to keep lower components the same.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func date(bySettingUnit unit: NSCalendar.Unit, value v: Int, of date: Date, options opts: NSCalendar.Options = []) -> Date?
```

## Parameters

- `unit`: The unit to set with the given value. For possible values, see [`NSCalendar.Unit`](unit.md).
- `v`: The value to set for the given calendar unit.
- `date`: The date to use to perform the calculation.
- `opts`: Options for the calculation. For possible values, see [`NSCalendar.Options`](options.md).

## Return Value

A new `NSDate` instance representing the date calculated by setting a specific component of a given date to a given value. If the unit already has that value, this may result in a date which is the same as the given date. If no such time exists for the specified components, the next available date is returned, which may be on a different calendar day.

## Discussion

Changing a component’s value often requires higher or coupled components to change as well. For example, setting the `weekday` to “Thursday” will require the `day` component to change its value, and possibly the `month` and `year` as well. You can use the [`nextDate(after:matching:value:options:)`](nextdate(after_matching_value_options_)~b63ded.md) method to specify more precise behavior for determining the next or previous date for a given date component.

## See Also

### Related Documentation

- [`nextDate(after:matching:value:options:)`](nextdate(after_matching_value_options_)~b63ded.md) — Returns the next date after a given date matching the given calendar unit value.

### Calculating Dates

- [`date(from:)`](date(from_)~6375df.md) — Returns a date representing the absolute time calculated from given components.
- [`date(byAdding:to:options:)`](date(byadding_to_options_)~98b421.md) — Returns a date representing the absolute time calculated by adding given components to a given date.
- [`date(byAdding:value:to:options:)`](date(byadding_value_to_options_)~29e987.md) — Returns a date representing the absolute time calculated by adding the value of a given component to a given date.
- [`date(bySettingHour:minute:second:of:options:)`](date(bysettinghour_minute_second_of_options_)~c8a4ed.md) — Creates a new date calculated with the given time.
- [`date(era:year:month:day:hour:minute:second:nanosecond:)`](date(era_year_month_day_hour_minute_second_nanosecond_)~f7d867.md) — Returns a date created with the given components.
- [`date(era:yearForWeekOfYear:weekOfYear:weekday:hour:minute:second:nanosecond:)`](date(era_yearforweekofyear_weekofyear_weekday_hour_minute_second_nanosecond_)~f30da4.md) — Returns a new date created with the given components base on a week-of-year value.
- [`nextWeekendStart(_:interval:options:after:)`](nextweekendstart(__interval_options_after_)~deaace.md) — Returns by reference the starting date and time interval range of the next weekend period after a given date.
