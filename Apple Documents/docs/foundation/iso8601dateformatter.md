---
title: "ISO8601DateFormatter"
path: /documentation/foundation/iso8601dateformatter
url: https://developer.apple.com/documentation/foundation/iso8601dateformatter
kind: class
module: Foundation
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# ISO8601DateFormatter

*Class*

A formatter that converts between dates and their ISO 8601 string representations.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```swift
class ISO8601DateFormatter
```

## Overview

The [`ISO8601DateFormatter`](iso8601dateformatter.md) class generates and parses string representations of dates following the [ISO 8601](http://www.iso.org/iso/home/standards/iso8601) standard. Use this class to create ISO 8601 representations of dates and create dates from text strings in ISO 8601 format.

> **Tip**
>
>  In Swift, you can use [`Date.ISO8601FormatStyle`](date/iso8601formatstyle.md) rather than [`ISO8601DateFormatter`](iso8601dateformatter.md). The [`FormatStyle`](formatstyle.md) API offers a declarative idiom for customizing the formatting of various types. Also, Foundation caches identical [`FormatStyle`](formatstyle.md) instances, so you don’t need to pass them around your app, or risk wasting memory with duplicate formatters.

## Topics

### Configuring the Formatter

- [`formatOptions`](iso8601dateformatter/formatoptions.md) — Options for generating and parsing ISO 8601 date representations. See [`ISO8601DateFormatter.Options`](iso8601dateformatter/options.md) for possible values.
- [`timeZone`](iso8601dateformatter/timezone.md) — The time zone used to create and parse date representations. When unspecified, GMT is used.

### Creating ISO 8601 Date Formatters

- [`init()`](iso8601dateformatter/init().md) — Initializes an ISO 8601 date formatter with default format, time zone, and options.

### Converting ISO 8601 Dates

- [`string(from:)`](iso8601dateformatter/string(from_)~d8553b.md) — Creates and returns an ISO 8601 formatted string representation of the specified date.
- [`date(from:)`](iso8601dateformatter/date(from_)~6375df.md) — Creates and returns a date object from the specified ISO 8601 formatted string representation.
- [`string(from:timeZone:formatOptions:)`](iso8601dateformatter/string(from_timezone_formatoptions_)~04d5ff.md) — Creates a representation of the specified date with a given time zone and format options.

### Constants

- [`ISO8601DateFormatter.Options`](iso8601dateformatter/options.md) — Options used to generate and parse ISO 8601 date representations.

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
- [`NSSecureCoding`](nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.

## See Also

### Dates and times

- [`DateFormatter`](dateformatter.md) — A formatter that converts between dates and their textual representations.
- [`DateComponentsFormatter`](datecomponentsformatter.md) — A formatter that creates string representations of quantities of time.
- [`RelativeDateTimeFormatter`](relativedatetimeformatter.md) — A formatter that creates locale-aware string representations of a relative date or time.
- [`DateIntervalFormatter`](dateintervalformatter.md) — A formatter that creates string representations of time intervals.
