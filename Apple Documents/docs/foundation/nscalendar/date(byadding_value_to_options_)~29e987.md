---
title: "date(byAdding:value:to:options:)"
path: /documentation/foundation/nscalendar/date(byadding:value:to:options:)
url: https://developer.apple.com/documentation/foundation/nscalendar/date(byadding:value:to:options:)
kind: method
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# date(byAdding:value:to:options:)

*Instance Method*

Returns a date representing the absolute time calculated by adding the value of a given component to a given date.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func date(byAdding unit: NSCalendar.Unit, value: Int, to date: Date, options: NSCalendar.Options = []) -> Date?
```

## Parameters

- `unit`: The unit to use for the calculation. For possible values, see [`NSCalendar.Unit`](unit.md).
- `value`: The value for the given unit.
- `date`: The date to use to perform the calculation.
- `options`: Options for the calculation. See [`NSCalendar.Options`](options.md) for possible values.

  If you specify a “wrap” option ([`wrapComponents`](options/wrapcomponents.md)), the specified components are incremented and wrap around to zero/one on overflow, but do not cause higher units to be incremented. When the wrap option is false, overflow in a unit carries into the higher units, as in typical addition.

## Return Value

A new `NSDate` object representing the absolute time calculated by adding to `date` the `value` of the given calendrical `unit` using the options specified by `options`. Returns `nil` if `date` falls outside the defined range of the receiver or if the computation cannot be performed.

## See Also

### Calculating Dates

- [`date(from:)`](date(from_)~6375df.md) — Returns a date representing the absolute time calculated from given components.
- [`date(byAdding:to:options:)`](date(byadding_to_options_)~98b421.md) — Returns a date representing the absolute time calculated by adding given components to a given date.
- [`date(bySettingHour:minute:second:of:options:)`](date(bysettinghour_minute_second_of_options_)~c8a4ed.md) — Creates a new date calculated with the given time.
- [`date(bySettingUnit:value:of:options:)`](date(bysettingunit_value_of_options_)~0fd5c3.md) — Returns a new date representing the date calculated by setting a specific component of a given date to a given value, while trying to keep lower components the same.
- [`date(era:year:month:day:hour:minute:second:nanosecond:)`](date(era_year_month_day_hour_minute_second_nanosecond_)~f7d867.md) — Returns a date created with the given components.
- [`date(era:yearForWeekOfYear:weekOfYear:weekday:hour:minute:second:nanosecond:)`](date(era_yearforweekofyear_weekofyear_weekday_hour_minute_second_nanosecond_)~f30da4.md) — Returns a new date created with the given components base on a week-of-year value.
- [`nextWeekendStart(_:interval:options:after:)`](nextweekendstart(__interval_options_after_)~deaace.md) — Returns by reference the starting date and time interval range of the next weekend period after a given date.
