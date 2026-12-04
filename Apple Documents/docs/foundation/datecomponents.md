---
title: "DateComponents"
path: /documentation/foundation/datecomponents
url: https://developer.apple.com/documentation/foundation/datecomponents
kind: struct
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# DateComponents

*Structure*

A date or time specified in terms of units (such as year, month, day, hour, and minute) to be evaluated in a calendar system and time zone.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
struct DateComponents
```

## Overview

`DateComponents` encapsulates the components of a date in an extendable, structured manner.

It is used to specify a date by providing the temporal components that make up a date and time in a particular calendar: hour, minutes, seconds, day, month, year, and so on. It can also be used to specify a duration of time, for example, 5 hours and 16 minutes. A `DateComponents` is not required to define all the component fields.

When a new instance of `DateComponents` is created, the date components are set to `nil`.

## Topics

### Initializing Date Components

- [`init(calendar:timeZone:era:year:month:day:hour:minute:second:nanosecond:weekday:weekdayOrdinal:quarter:weekOfMonth:weekOfYear:yearForWeekOfYear:)`](datecomponents/init(calendar_timezone_era_year_month_day_hour_minute_second_nanosecond_weekday_weekdayordinal_quarter_weekofmonth_weeko~88cf40.md) — Initializes a date components value, optionally specifying values for its fields.
- [`calendar`](datecomponents/calendar.md) — The calendar used to interpret the other values in this structure.
- [`timeZone`](datecomponents/timezone.md) — A time zone.

### Validating a Date

- [`isValidDate`](datecomponents/isvaliddate.md) — Indicates whether the current combination of properties represents a date which exists in the current calendar.
- [`isValidDate(in:)`](datecomponents/isvaliddate(in_)~d37650.md) — Indicates whether the current combination of properties represents a date which exists in the specified calendar.
- [`date`](datecomponents/date.md) — The date calculated from the current components using the stored calendar.

### Accessing Months and Years

- [`era`](datecomponents/era.md) — An era or count of eras.
- [`year`](datecomponents/year.md) — A year or count of years.
- [`yearForWeekOfYear`](datecomponents/yearforweekofyear.md) — The year corresponding to a week-counting week.
- [`quarter`](datecomponents/quarter.md) — A quarter or count of quarters.
- [`month`](datecomponents/month.md) — A month or count of months.
- [`isLeapMonth`](datecomponents/isleapmonth.md) — Set to true if these components represent a leap month.

### Accessing Weeks and Days

- [`weekOfMonth`](datecomponents/weekofmonth.md) — A week of the month or a count of weeks of the month.
- [`weekOfYear`](datecomponents/weekofyear.md) — A week of the year or count of the weeks of the year.
- [`weekday`](datecomponents/weekday.md) — A weekday or count of weekdays.
- [`weekdayOrdinal`](datecomponents/weekdayordinal.md) — A weekday ordinal or count of weekday ordinals.
- [`day`](datecomponents/day.md) — A day or count of days.

### Accessing Hours and Seconds

- [`hour`](datecomponents/hour.md) — An hour or count of hours.
- [`minute`](datecomponents/minute.md) — A minute or count of minutes.
- [`second`](datecomponents/second.md) — A second or count of seconds.
- [`nanosecond`](datecomponents/nanosecond.md) — A nanosecond or count of nanoseconds.

### Accessing Calendar Components

- [`value(for:)`](datecomponents/value(for_)~458305.md) — Returns the value of one of the properties, using an enumeration value instead of a property name.
- [`setValue(_:for:)`](datecomponents/setvalue(__for_)~b572af.md) — Set the value of one of the properties, using an enumeration value instead of a property name.
- [`Calendar.Component`](calendar/component.md) — An enumeration for the various components of a calendar date.

### Using Reference Types

- [`NSDateComponents`](nsdatecomponents.md) — An object that specifies a date or time in terms of units (such as year, month, day, hour, and minute) to be evaluated in a calendar system and time zone.

### Structures

- [`DateComponents.HTTPFormatStyle`](datecomponents/httpformatstyle.md) — Converts `DateComponents` into RFC 9110-compatible “HTTP date” `String`, and parses in the reverse direction. This parser does not do validation on the individual values of the components. An optional date can be created from the result ...
- [`DateComponents.ISO8601FormatStyle`](datecomponents/iso8601formatstyle.md) — Options for generating and parsing string representations of dates following the ISO 8601 standard.

### Initializers

- [`init(_:strategy:)`](datecomponents/init(__strategy_)-62hv8~d93f6f.md) — Creates a new `DateComponents` by parsing the given string representation.
- [`init(_:strategy:)`](datecomponents/init(__strategy_)-84m93~412f21.md) — Creates a new `DateComponents` by parsing the given representation.
- [`init(subscriptionPeriod:)`](datecomponents/init(subscriptionperiod_)~03df21.md)

### Instance Properties

- [`dayOfYear`](datecomponents/dayofyear.md) — A day of the year. For example, in the Gregorian calendar, can go from 1 to 365 or 1 to 366 in leap years.
- [`isRepeatedDay`](datecomponents/isrepeatedday.md) — Set to true if these components represent a repeated day.

### Instance Methods

- [`formatted(_:)`](datecomponents/formatted(__)~a4aaa2.md) — Converts `self` to its textual representation.

### Type Aliases

- [`DateComponents.Specification`](datecomponents/specification.md)
- [`DateComponents.UnwrappedType`](datecomponents/unwrappedtype.md)
- [`DateComponents.ValueType`](datecomponents/valuetype.md)

### Type Properties

- [`defaultResolverSpecification`](datecomponents/defaultresolverspecification.md)

## Relationships

### Conforms To

- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomReflectable`](../swift/customreflectable.md) — A type that explicitly supplies its own mirror.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Decodable`](../swift/decodable.md) — A type that can decode itself from an external representation.
- [`Encodable`](../swift/encodable.md) — A type that can encode itself to an external representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`IntentValueConvertible`](../appintents/intentvalueconvertible.md) — A protocol that allows the system to use types to as app intent parameters or properties.
- [`IntentValueExpressing`](../appintents/intentvalueexpressing.md) — A protocol for types that can create intent value expressions.
- [`ReferenceConvertible`](referenceconvertible.md) — A decoration applied to types that are backed by a Foundation reference type.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Calendrical Calculations

- [`Calendar`](calendar.md) — A definition of the relationships between calendar units and absolute points in time, providing features for calculation and comparison of dates.
- [`TimeZone`](timezone.md) — Information about standard time conventions associated with a specific geopolitical region.
