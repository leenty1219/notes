---
title: "nextWeekendStart(_:interval:options:after:)"
path: /documentation/foundation/nscalendar/nextweekendstart(_:interval:options:after:)
url: https://developer.apple.com/documentation/foundation/nscalendar/nextweekendstart(_:interval:options:after:)
kind: method
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# nextWeekendStart(_:interval:options:after:)

*Instance Method*

Returns by reference the starting date and time interval range of the next weekend period after a given date.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func nextWeekendStart(_ datep: AutoreleasingUnsafeMutablePointer<NSDate?>?, interval tip: UnsafeMutablePointer<TimeInterval>?, options: NSCalendar.Options = [], after date: Date) -> Bool
```

## Parameters

- `datep`: Upon return, contains the starting date of the next weekend period.
- `tip`: Upon return, contains the time interval of the next weekend period.
- `options`: Options for the calculation. If you specify a backward search option ([`searchBackwards`](options/searchbackwards.md)), the starting date and time interval range of the preceding weekend period will be returned by reference instead.
- `date`: The date for which to perform the calculation.

## Return Value

[`false`](../../swift/false.md) if the calendar and locale do not have the concept of a weekend, otherwise [`true`](../../swift/true.md).

## Discussion

Note that a particular calendar day may not necessarily fall entirely within a weekend period, as weekends can start in the middle of a day in some calendars and locales.

## See Also

### Calculating Dates

- [`date(from:)`](date(from_)~6375df.md) — Returns a date representing the absolute time calculated from given components.
- [`date(byAdding:to:options:)`](date(byadding_to_options_)~98b421.md) — Returns a date representing the absolute time calculated by adding given components to a given date.
- [`date(byAdding:value:to:options:)`](date(byadding_value_to_options_)~29e987.md) — Returns a date representing the absolute time calculated by adding the value of a given component to a given date.
- [`date(bySettingHour:minute:second:of:options:)`](date(bysettinghour_minute_second_of_options_)~c8a4ed.md) — Creates a new date calculated with the given time.
- [`date(bySettingUnit:value:of:options:)`](date(bysettingunit_value_of_options_)~0fd5c3.md) — Returns a new date representing the date calculated by setting a specific component of a given date to a given value, while trying to keep lower components the same.
- [`date(era:year:month:day:hour:minute:second:nanosecond:)`](date(era_year_month_day_hour_minute_second_nanosecond_)~f7d867.md) — Returns a date created with the given components.
- [`date(era:yearForWeekOfYear:weekOfYear:weekday:hour:minute:second:nanosecond:)`](date(era_yearforweekofyear_weekofyear_weekday_hour_minute_second_nanosecond_)~f30da4.md) — Returns a new date created with the given components base on a week-of-year value.
