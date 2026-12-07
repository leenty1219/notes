---
title: "NSCalendar.Unit"
path: /documentation/foundation/nscalendar/unit
url: https://developer.apple.com/documentation/foundation/nscalendar/unit
kind: struct
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSCalendar.Unit

*Structure*

Calendrical units such as year, month, day and hour.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
struct Unit
```

## Overview

Calendar units may be used as a bit mask to specify a combination of units. Values in this enumeration are equal to the corresponding constants in `CFCalendarUnit`.

## Topics

### Initializers

- [`init(rawValue:)`](unit/init(rawvalue_)~856649.md) — Creates a new calendar unit from the raw value.

### Specifying Years and Months

- [`era`](unit/era.md) — Identifier for the era unit.
- [`year`](unit/year.md) — Identifier for the year unit.
- [`yearForWeekOfYear`](unit/yearforweekofyear.md) — Identifier for the week-counting year unit.
- [`quarter`](unit/quarter.md) — Identifier for the quarter of the calendar.
- [`month`](unit/month.md) — Identifier for the month unit.
- [`isLeapMonth`](unit/isleapmonth.md) — Identifier for the time zone of a date components object.

### Specifying Weeks and Days

- [`weekOfYear`](unit/weekofyear.md) — Identifier for the week of the year calendar unit.
- [`weekOfMonth`](unit/weekofmonth.md) — Identifier for the week of the month calendar unit.
- [`weekday`](unit/weekday.md) — Identifier for the weekday unit.
- [`weekdayOrdinal`](unit/weekdayordinal.md) — Identifier for the ordinal weekday unit.
- [`day`](unit/day.md) — Identifier for the day unit.
- [`dayOfYear`](unit/dayofyear.md) — Identifier for the nanosecond unit.
- [`isRepeatedDay`](unit/isrepeatedday.md) — Identifier for the time zone of a date components object.

### Specifying Hours, Minutes, and Seconds

- [`hour`](unit/hour.md) — Identifier for the hour unit.
- [`minute`](unit/minute.md) — Identifier for the minute unit.
- [`second`](unit/second.md) — Identifier for the second unit.
- [`nanosecond`](unit/nanosecond.md) — Identifier for the nanosecond unit.

### Specifying Calendars and Time Zones

- [`calendar`](unit/calendar.md) — Identifier for the calendar of a date components object.
- [`timeZone`](unit/timezone.md) — Identifier for the time zone of a date components object.

### Deprecated

- [`NSEraCalendarUnit`](unit/nseracalendarunit.md) — Specifies the era unit. *(deprecated)*
- [`NSYearCalendarUnit`](unit/nsyearcalendarunit.md) — Specifies the year unit. *(deprecated)*
- [`NSMonthCalendarUnit`](unit/nsmonthcalendarunit.md) — Specifies the month unit. *(deprecated)*
- [`NSDayCalendarUnit`](unit/nsdaycalendarunit.md) — Specifies the day unit. *(deprecated)*
- [`NSHourCalendarUnit`](unit/nshourcalendarunit.md) — Specifies the hour unit. *(deprecated)*
- [`NSMinuteCalendarUnit`](unit/nsminutecalendarunit.md) — Specifies the minute unit. *(deprecated)*
- [`NSSecondCalendarUnit`](unit/nssecondcalendarunit.md) — Specifies the second unit. *(deprecated)*
- [`NSWeekCalendarUnit`](unit/nsweekcalendarunit.md) — Specifies the week unit. *(deprecated)*
- [`NSWeekdayCalendarUnit`](unit/nsweekdaycalendarunit.md) — Specifies the weekday unit. *(deprecated)*
- [`NSWeekdayOrdinalCalendarUnit`](unit/nsweekdayordinalcalendarunit.md) — Specifies the ordinal weekday unit. *(deprecated)*
- [`NSQuarterCalendarUnit`](unit/nsquartercalendarunit.md) — Specifies the quarter unit. *(deprecated)*
- [`NSWeekOfMonthCalendarUnit`](unit/nsweekofmonthcalendarunit.md) — Specifies the original week of a month calendar unit. *(deprecated)*
- [`NSWeekOfYearCalendarUnit`](unit/nsweekofyearcalendarunit.md) — Specifies the original week of the year calendar unit. *(deprecated)*
- [`NSYearForWeekOfYearCalendarUnit`](unit/nsyearforweekofyearcalendarunit.md) — Specifies the year when the calendar is being interpreted as a week-based calendar. *(deprecated)*
- [`NSCalendarCalendarUnit`](unit/nscalendarcalendarunit.md) — Specifies the calendar of the calendar. *(deprecated)*
- [`NSTimeZoneCalendarUnit`](unit/nstimezonecalendarunit.md) — Specifies the time zone of the calendar as an `NSTimeZone`. *(deprecated)*
- [`NSEraCalendarUnit`](unit/nseracalendarunit.md) — Specifies the era unit. *(deprecated)*
- [`NSYearCalendarUnit`](unit/nsyearcalendarunit.md) — Specifies the year unit. *(deprecated)*
- [`NSMonthCalendarUnit`](unit/nsmonthcalendarunit.md) — Specifies the month unit. *(deprecated)*
- [`NSDayCalendarUnit`](unit/nsdaycalendarunit.md) — Specifies the day unit. *(deprecated)*
- [`NSHourCalendarUnit`](unit/nshourcalendarunit.md) — Specifies the hour unit. *(deprecated)*
- [`NSMinuteCalendarUnit`](unit/nsminutecalendarunit.md) — Specifies the minute unit. *(deprecated)*
- [`NSSecondCalendarUnit`](unit/nssecondcalendarunit.md) — Specifies the second unit. *(deprecated)*
- [`NSWeekCalendarUnit`](unit/nsweekcalendarunit.md) — Specifies the week unit. *(deprecated)*
- [`NSWeekdayCalendarUnit`](unit/nsweekdaycalendarunit.md) — Specifies the weekday unit. *(deprecated)*
- [`NSWeekdayOrdinalCalendarUnit`](unit/nsweekdayordinalcalendarunit.md) — Specifies the ordinal weekday unit. *(deprecated)*
- [`NSQuarterCalendarUnit`](unit/nsquartercalendarunit.md) — Specifies the quarter unit. *(deprecated)*
- [`NSWeekOfMonthCalendarUnit`](unit/nsweekofmonthcalendarunit.md) — Specifies the original week of a month calendar unit. *(deprecated)*
- [`NSWeekOfYearCalendarUnit`](unit/nsweekofyearcalendarunit.md) — Specifies the original week of the year calendar unit. *(deprecated)*
- [`NSYearForWeekOfYearCalendarUnit`](unit/nsyearforweekofyearcalendarunit.md) — Specifies the year when the calendar is being interpreted as a week-based calendar. *(deprecated)*
- [`NSCalendarCalendarUnit`](unit/nscalendarcalendarunit.md) — Specifies the calendar of the calendar. *(deprecated)*
- [`NSTimeZoneCalendarUnit`](unit/nstimezonecalendarunit.md) — Specifies the time zone of the calendar as an `NSTimeZone`. *(deprecated)*

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`ExpressibleByArrayLiteral`](../../swift/expressiblebyarrayliteral.md) — A type that can be initialized using an array literal.
- [`OptionSet`](../../swift/optionset.md) — A type that presents a mathematical set interface to a bit set.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`SetAlgebra`](../../swift/setalgebra.md) — A type that provides mathematical set operations.

## See Also

### Getting Calendar Information

- [`calendarIdentifier`](calendaridentifier.md) — An identifier for the calendar.
- [`firstWeekday`](firstweekday.md) — The index of the first weekday of the receiver.
- [`locale`](locale.md) — The locale of the receiver.
- [`timeZone`](timezone.md) — The time zone for the calendar.
- [`maximumRange(of:)`](maximumrange(of_)~74fc5a.md) — Returns the maximum range limits of the values that a given unit can take on.
- [`minimumRange(of:)`](minimumrange(of_)~cdf6cc.md) — Returns the minimum range limits of the values that a given unit can take on.
- [`minimumDaysInFirstWeek`](minimumdaysinfirstweek.md) — The minimum number of days in the first week of the receiver.
- [`ordinality(of:in:for:)`](ordinality(of_in_for_)~887df6.md) — Returns, for a given absolute time, the ordinal number of a smaller calendar unit (such as a day) within a specified larger calendar unit (such as a week).
- [`range(of:in:for:)`](range(of_in_for_)~4b3c67.md) — Returns the range of absolute time values that a smaller calendar unit (such as a day) can take on in a larger calendar unit (such as a month) that includes a specified absolute time.
- [`range(of:start:interval:for:)`](range(of_start_interval_for_)~db2268.md) — Returns by reference the starting time and duration of a given calendar unit that contains a given date.
- [`range(ofWeekendStart:interval:containing:)`](range(ofweekendstart_interval_containing_)~db8d6c.md) — Returns whether a given date falls within a weekend period, and if so, returns by reference the start date and time interval of the weekend range.
