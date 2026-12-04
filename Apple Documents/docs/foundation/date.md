---
title: "Date"
path: /documentation/foundation/date
url: https://developer.apple.com/documentation/foundation/date
kind: struct
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# Date

*Structure*

A specific point in time, independent of any calendar or time zone.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
struct Date
```

## Mentioned in

- [Encoding and Decoding Custom Types](encoding-and-decoding-custom-types.md)

## Overview

A [`Date`](date.md) value encapsulates a single point in time, independent of any particular calendrical system or time zone. Date values represent a time interval relative to an absolute reference date.

The [`Date`](date.md) structure provides methods for comparing dates, calculating the time interval between two dates, and creating a new date from a time interval relative to another date. Use date values in conjunction with [`DateFormatter`](dateformatter.md) instances to create localized representations of dates and times and with [`Calendar`](calendar.md) instances to perform calendar arithmetic.

[`Date`](date.md) bridges to the [`NSDate`](nsdate.md) class. You can use these interchangeably in code that interacts with Objective-C APIs.

## Topics

### Creating a Date

- [`init()`](date/init().md) — Creates a date value initialized to the current date and time.
- [`init(timeIntervalSinceNow:)`](date/init(timeintervalsincenow_)~7a602a.md) — Creates a date value initialized relative to the current date and time by a given number of seconds.
- [`init(timeInterval:since:)`](date/init(timeinterval_since_)~c7bd76.md) — Creates a date value initialized relative to another given date by a given number of seconds.
- [`init(timeIntervalSinceReferenceDate:)`](date/init(timeintervalsincereferencedate_)~51d617.md) — Creates a date value initialized relative to 00:00:00 UTC on 1 January 2001 by a given number of seconds.
- [`init(timeIntervalSince1970:)`](date/init(timeintervalsince1970_)~d94a6b.md) — Creates a date value initialized relative to 00:00:00 UTC on 1 January 1970 by a given number of seconds.

### Retrieving the Current Date

- [`now`](date/now.md) — Returns a date instance that represents the current date and time, at the moment of access.

### Getting Temporal Boundaries

- [`distantFuture`](date/distantfuture.md) — A date value representing a date in the distant future.
- [`distantPast`](date/distantpast.md) — A date value representing a date in the distant past.

### Comparing Dates

- [`==(_:_:)`](date/==(____)~01cdb1.md) — Returns true if the two `Date` values represent the same point in time.
- [`>(_:_:)`](date/_(____)-880ns~9562ea.md) — Returns true if the left hand `Date` is later in time than the right hand `Date`.
- [`>=(_:_:)`](date/_=(____)-9dues~ef77c5.md) — Returns true if the left hand `Date` is later in time than or equal to the right hand `Date`.
- [`<(_:_:)`](date/_(____)-42kro~684a21.md) — Returns true if the left hand `Date` is earlier in time than the right hand `Date`.
- [`<=(_:_:)`](date/_=(____)-9co12~c22e1b.md) — Returns true if the left hand `Date` is earlier in time than or equal to the right hand `Date`.
- [`compare(_:)`](date/compare(__)~fdc881.md) — Compares another date to this one.
- [`distance(to:)`](date/distance(to_)~55ea9d.md) — Returns the distance from this date to another date, specified as a time interval.

### Getting Time Intervals

- [`timeIntervalSince(_:)`](date/timeintervalsince(__)~1125cb.md) — Returns the interval between this date and another given date.
- [`timeIntervalSinceNow`](date/timeintervalsincenow.md) — The time interval between the date value and the current date and time.
- [`timeIntervalSinceReferenceDate`](date/timeintervalsincereferencedate-swift.property.md) — The interval between the date value and 00:00:00 UTC on 1 January 2001.
- [`timeIntervalSince1970`](date/timeintervalsince1970.md) — The interval between the date value and 00:00:00 UTC on 1 January 1970.
- [`timeIntervalSinceReferenceDate`](date/timeintervalsincereferencedate-swift.type.property.md) — The interval between 00:00:00 UTC on 1 January 2001 and the current date and time.
- [`timeIntervalBetween1970AndReferenceDate`](date/timeintervalbetween1970andreferencedate.md) — The number of seconds from 1 January 1970 to the reference date, 1 January 2001.
- [`Date.Stride`](date/stride.md) — A type alias to define the stride of a date.

### Adding or Subtracting a Time Interval

- [`addTimeInterval(_:)`](date/addtimeinterval(__)~34a568.md) — Adds a time interval to this date.
- [`addingTimeInterval(_:)`](date/addingtimeinterval(__)~412366.md) — Creates a new date value by adding a time interval to this date.
- [`advanced(by:)`](date/advanced(by_)~eca6cf.md) — Returns a date offset the specified time interval from this date.
- [`+(_:_:)`](date/+(____)~18b903.md) — Returns a date with a specified amount of time added to it.
- [`+=(_:_:)`](date/+=(____)~89f1d4.md) — Adds a time interval to a date.
- [`-(_:_:)`](date/-(____)~1104cb.md) — Returns a `Date` with a specified amount of time subtracted from it.
- [`-=(_:_:)`](date/-=(____)~cf2fc6.md) — Subtract a `TimeInterval` from a `Date`.

### Formatting a Date

- [`formatted()`](date/formatted().md) — Generates a locale-aware string representation of a date using the default date format style.
- [`formatted(date:time:)`](date/formatted(date_time_)~0d3444.md) — Generates a locale-aware string representation of a date using specified date and time format styles.
- [`formatted(_:)`](date/formatted(__)~a4aaa2.md) — Generates a locale-aware string representation of a date using the specified date format style.
- [`Date.FormatStyle`](date/formatstyle.md) — A structure that creates a locale-appropriate string representation of a date instance and converts strings of dates and times into date instances.
- [`Date.RelativeFormatStyle`](date/relativeformatstyle.md) — A format style that forms locale-aware string representations of a relative date or time.
- [`Date.IntervalFormatStyle`](date/intervalformatstyle.md) — A format style that creates string representations of date intervals.
- [`ISO8601Format(_:)`](date/iso8601format(__)~89279c.md) — Generates a locale-aware string representation of a date using the ISO 8601 date format.
- [`Date.ISO8601FormatStyle`](date/iso8601formatstyle.md) — A type that converts between dates and their ISO-8601 string representations.

### Describing Dates

- [`description`](date/description.md) — The representation is useful for debugging only. There are a number of options to acquire a formatted string for a date including: date formatters (see [NSDateFormatter](//apple_ref/occ/cl/NSDateFormatter) and [Data Formatting Guide](//a...
- [`description(with:)`](date/description(with_)~40f07a.md) — Returns a string representation of the receiver using the given locale.
- [`customPlaygroundQuickLook`](date/customplaygroundquicklook.md) — A custom playground Quick Look for the date. *(deprecated)*

### Working with notification messages

- [`Date.SystemClockDidChangeMessage`](date/systemclockdidchangemessage.md) — A message the system sends when the system clock changes.

### Using Reference Types

- [`NSDate`](nsdate.md) — A representation of a specific point in time, independent of any calendar or time zone.

### Structures

- [`Date.AnchoredRelativeFormatStyle`](date/anchoredrelativeformatstyle.md) — A relative format style that is detached from the system time, and instead formats an anchor date relative to the format input.
- [`Date.AttributedStyle`](date/attributedstyle.md) — A structure that creates a locale-appropriate attributed string representation of a date instance. *(deprecated)*
- [`Date.ComponentsFormatStyle`](date/componentsformatstyle.md) — A style for formatting a date interval in terms of specific date components.
- [`Date.FormatString`](date/formatstring.md) — A type that represents a fixed date format string using string interpolation.
- [`Date.HTTPFormatStyle`](date/httpformatstyle.md) — Options for generating and parsing string representations of dates following the HTTP date format from [RFC 9110 § 5.6.7](https://www.rfc-editor.org/rfc/rfc9110.html#http.date).
- [`Date.ParseStrategy`](date/parsestrategy.md) — Options for parsing string representations of dates to create a `Date` instance.
- [`Date.VerbatimFormatStyle`](date/verbatimformatstyle.md) — A style that formats a date with an explicitly-specified style.

### Initializers

- [`init(_:strategy:)`](date/init(__strategy_)-2oqi~8bdee3.md)
- [`init(_:strategy:)`](date/init(__strategy_)-6cq9s~d57bda.md)

### Type Aliases

- [`Date.Specification`](date/specification.md)
- [`Date.UnwrappedType`](date/unwrappedtype.md)
- [`Date.ValueType`](date/valuetype.md)

### Type Properties

- [`defaultResolverSpecification`](date/defaultresolverspecification.md)

### Default Implementations

- [CustomStringConvertible Implementations](date/customstringconvertible-implementations.md)
- [Strideable Implementations](date/strideable-implementations.md)

## Relationships

### Conforms To

- [`CKRecordValueProtocol`](../cloudkit/ckrecordvalueprotocol.md) — A description of a CloudKit record value.
- [`CVAttachmentValueRepresentable`](../corevideo/cvattachmentvaluerepresentable.md) — Allows Swift types to be used as buffer attachment value.
- [`Comparable`](../swift/comparable.md) — A type that can be compared using the relational operators `<`, `<=`, `>=`, and `>`.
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
- [`Plottable`](../charts/plottable.md) — A type that can serve as data to plot in a chart.
- [`PrimitivePlottableProtocol`](../charts/primitiveplottableprotocol.md) — A type that represents the primitive plottable types supported by the framework. Don’t use this type directly.
- [`ReferenceConvertible`](referenceconvertible.md) — A decoration applied to types that are backed by a Foundation reference type.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`Strideable`](../swift/strideable.md) — A type representing continuous, one-dimensional values that can be offset and measured.

## See Also

### Date Representations

- [`DateInterval`](dateinterval.md) — The span of time between a specific start date and end date.
- [`TimeInterval`](timeinterval.md) — A number of seconds.
