---
title: "DateComponents.ISO8601FormatStyle"
path: /documentation/foundation/datecomponents/iso8601formatstyle
url: https://developer.apple.com/documentation/foundation/datecomponents/iso8601formatstyle
kind: struct
module: Foundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# DateComponents.ISO8601FormatStyle

*Structure*

Options for generating and parsing string representations of dates following the ISO 8601 standard.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
struct ISO8601FormatStyle
```

## Topics

### Initializers

- [`init(dateSeparator:dateTimeSeparator:timeSeparator:timeZoneSeparator:includingFractionalSeconds:timeZone:)`](iso8601formatstyle/init(dateseparator_datetimeseparator_timeseparator_timezoneseparator_includingfractionalseconds_timezone_)~9c5452.md)

### Instance Properties

- [`dateSeparator`](iso8601formatstyle/dateseparator.md)
- [`dateTimeSeparator`](iso8601formatstyle/datetimeseparator.md)
- [`includingFractionalSeconds`](iso8601formatstyle/includingfractionalseconds.md) — If set, fractional seconds will be present in formatted output. Fractional seconds may be present in parsing regardless of the setting of this property.
- [`timeSeparator`](iso8601formatstyle/timeseparator.md)
- [`timeZone`](iso8601formatstyle/timezone.md) — The time zone to use to create and parse date representations.
- [`timeZoneSeparator`](iso8601formatstyle/timezoneseparator.md)

### Instance Methods

- [`dateSeparator(_:)`](iso8601formatstyle/dateseparator(__)~afa2fd.md)
- [`dateTimeSeparator(_:)`](iso8601formatstyle/datetimeseparator(__)~e0a7db.md)
- [`day()`](iso8601formatstyle/day().md)
- [`month()`](iso8601formatstyle/month().md)
- [`time(includingFractionalSeconds:)`](iso8601formatstyle/time(includingfractionalseconds_)~615919.md)
- [`timeSeparator(_:)`](iso8601formatstyle/timeseparator(__)~49f99c.md)
- [`timeZone(separator:)`](iso8601formatstyle/timezone(separator_)~ec1a44.md)
- [`timeZoneSeparator(_:)`](iso8601formatstyle/timezoneseparator(__)~39389e.md)
- [`weekOfYear()`](iso8601formatstyle/weekofyear().md)
- [`year()`](iso8601formatstyle/year().md)

## Relationships

### Conforms To

- [`Copyable`](../../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`CustomConsumingRegexComponent`](../../swift/customconsumingregexcomponent.md)
- [`Decodable`](../../swift/decodable.md) — A type that can decode itself from an external representation.
- [`Encodable`](../../swift/encodable.md) — A type that can encode itself to an external representation.
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`FormatStyle`](../formatstyle.md) — A type that converts a given data type into a representation in another type, such as a string.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`ParseStrategy`](../parsestrategy.md) — A type that parses an input representation, such as a formatted string, into a provided data type.
- [`ParseableFormatStyle`](../parseableformatstyle.md) — A type that can convert a given input data type into a representation in an output type.
- [`RegexComponent`](../../swift/regexcomponent.md) — A type that represents a regular expression.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
