---
title: "Date.FormatStyle.Symbol.Minute"
path: /documentation/foundation/date/formatstyle/symbol/minute
url: https://developer.apple.com/documentation/foundation/date/formatstyle/symbol/minute
kind: struct
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# Date.FormatStyle.Symbol.Minute

*Structure*

A type that specifies the format for the minutes in a date format style.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
struct Minute
```

## Overview

The type [`Date.FormatStyle.Symbol.Minute`](minute.md) includes static factory variables that create custom [`Date.FormatStyle.Symbol.Minute`](minute.md) objects:

| Factory variable | Description |
|---|---|
| [`defaultDigits`](minute/defaultdigits.md) | The minimum number of digits that represents the  numeric minute. For example, `1`, `18`. |
| [`twoDigits`](minute/twodigits.md) | Two-digit numeric minute, zero-padded if necessary. For example, `01`, `18`. |

To customize the minute format in a string representation of a `Date`, use [`minute(_:)`](../minute(__)~8c3127.md). The following example shows a variety of [`Date.FormatStyle.Symbol.Minute`](minute.md) format styles applied to a date.

```swift
let meetingDate = Date() // Feb 9, 2021 at 3:05 PM
meetingDate.formatted(Date.FormatStyle().minute(.defaultDigits)) // 5
meetingDate.formatted(Date.FormatStyle().minute(.twoDigits)) // 05
meetingDate.formatted(Date.FormatStyle().minute()) // 5
```

If no format is specified as a parameter, the [`defaultDigits`](minute/defaultdigits.md) static variable is the default format.

For more information about formatting dates, see the [`Date.FormatStyle`](../../formatstyle.md).

## Topics

### Modifying a Minute

- [`defaultDigits`](minute/defaultdigits.md) — The custom minute format style showing the minimum number of digits that represents the numeric minute.
- [`twoDigits`](minute/twodigits.md) — The custom format style that shows the two-digit numeric minute, zero-padded if necessary.

### Comparing a Minute

- [`==(_:_:)`](../../==(____)~01cdb1.md) — Returns true if the two `Date` values represent the same point in time.

### Type Properties

- [`omitted`](minute/omitted.md) — The option for not including the symbol in the formatted output.

## Relationships

### Conforms To

- [`Equatable`](../../../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../../../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Modifying Date Style Format Symbols

- [`Date.FormatStyle.Symbol.CyclicYear`](cyclicyear.md) — A type that specifies a format for a cyclic year in a date format style.
- [`Date.FormatStyle.Symbol.Day`](day.md) — A type that specifies the format for a day in a date format style.
- [`Date.FormatStyle.Symbol.DayOfYear`](dayofyear.md) — A type that specifies the format for the day of the year in a date format style.
- [`Date.FormatStyle.Symbol.DayPeriod`](dayperiod.md) — A type that specifies a format for the time period in a date format style.
- [`Date.FormatStyle.Symbol.Era`](era.md) — A type that specifies a format for the era in a date format style.
- [`Date.FormatStyle.Symbol.Hour`](hour.md) — A type that specifies a format for the hour in a date format style.
- [`Date.FormatStyle.Symbol.Month`](month.md) — A type that specifies a format for the month in a date format style.
- [`Date.FormatStyle.Symbol.Quarter`](quarter.md) — A type that specifies the format for the quarter in a date format style.
- [`Date.FormatStyle.Symbol.Second`](second.md) — A type that specifies the format for the seconds in a date format style.
- [`Date.FormatStyle.Symbol.SecondFraction`](secondfraction.md) — A type that specifies the format for the second fraction in a date format style.
- [`Date.FormatStyle.Symbol.StandaloneMonth`](standalonemonth.md) — A type that specifies the format for a standalone month.
- [`Date.FormatStyle.Symbol.StandaloneQuarter`](standalonequarter.md) — A type that specifies the format for a standalone quarter.
- [`Date.FormatStyle.Symbol.StandaloneWeekday`](standaloneweekday.md) — A type that specifies the format for a standalone weekday.
- [`Date.FormatStyle.Symbol.TimeZone`](timezone.md) — A type that specifies a format for the time zone in a date format style.
- [`Date.FormatStyle.Symbol.VerbatimHour`](verbatimhour.md) — A type that specifies a format for the hour in a date format style.
