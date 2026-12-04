---
title: "RelativeDateTimeFormatter"
path: /documentation/foundation/relativedatetimeformatter
url: https://developer.apple.com/documentation/foundation/relativedatetimeformatter
kind: class
module: Foundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# RelativeDateTimeFormatter

*Class*

A formatter that creates locale-aware string representations of a relative date or time.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
class RelativeDateTimeFormatter
```

## Overview

Use the strings that the formatter produces, such as “1 hour ago”, “in 2 weeks”, “yesterday”, and “tomorrow” as standalone strings. Embedding them in other strings may not be grammatically correct.

## Topics

### Converting Dates to Formatted Strings

- [`localizedString(for:relativeTo:)`](relativedatetimeformatter/localizedstring(for_relativeto_)~df4f06.md) — Formats the date interval from the reference date to the specified date using the formatter’s calendar.
- [`localizedString(from:)`](relativedatetimeformatter/localizedstring(from_)~ea1b58.md) — Formats a relative time represented by the specified date components.
- [`localizedString(fromTimeInterval:)`](relativedatetimeformatter/localizedstring(fromtimeinterval_)~ba2b1a.md) — Formats the specified time interval using the formatter’s calendar.
- [`string(for:)`](relativedatetimeformatter/string(for_)~5fe107.md) — Creates a formatted string for a date relative to the current date and time.

### Configuring Formatter Options

- [`calendar`](relativedatetimeformatter/calendar.md) — The calendar to use for formatting values that don’t have an inherent calendar of their own.
- [`locale`](relativedatetimeformatter/locale.md) — The locale to use when formatting the date.
- [`dateTimeStyle`](relativedatetimeformatter/datetimestyle-swift.property.md) — The style to use when describing a relative date, for example “yesterday” or “1 day ago”.
- [`RelativeDateTimeFormatter.DateTimeStyle`](relativedatetimeformatter/datetimestyle-swift.enum.md) — A type that represents the style to use when formatting relative dates, such as “1 week ago” or “last week”.
- [`unitsStyle`](relativedatetimeformatter/unitsstyle-swift.property.md) — The style to use when formatting the quantity or the name of the unit, such as “1 day ago” or “one day ago”.
- [`RelativeDateTimeFormatter.UnitsStyle`](relativedatetimeformatter/unitsstyle-swift.enum.md) — A type that represents the style to use when formatting the units of relative dates.
- [`formattingContext`](relativedatetimeformatter/formattingcontext.md) — A description of where the formatted string will appear, allowing the formatter to capitalize the output appropriately.

## Relationships

### Inherits From

- [`Formatter`](formatter.md) — An abstract class that declares an interface for objects that create, interpret, and validate the textual representation of values.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSCopying`](nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Dates and times

- [`DateFormatter`](dateformatter.md) — A formatter that converts between dates and their textual representations.
- [`DateComponentsFormatter`](datecomponentsformatter.md) — A formatter that creates string representations of quantities of time.
- [`DateIntervalFormatter`](dateintervalformatter.md) — A formatter that creates string representations of time intervals.
- [`ISO8601DateFormatter`](iso8601dateformatter.md) — A formatter that converts between dates and their ISO 8601 string representations.
