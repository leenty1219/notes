---
title: "ParseStrategy"
path: /documentation/foundation/parsestrategy
url: https://developer.apple.com/documentation/foundation/parsestrategy
kind: protocol
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# ParseStrategy

*Protocol*

A type that parses an input representation, such as a formatted string, into a provided data type.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
protocol ParseStrategy : Decodable, Encodable, Hashable
```

## Overview

A [`ParseStrategy`](parsestrategy.md) allows you to convert a formatted representation into a data type, using one of two approaches:

- Initialize the data type by calling an initializer of that type that takes a formatted instance and a parse strategy as parameters. For example, you can create a [`Decimal`](decimal.md) from a formatted string with the initializer [`init(_:format:lenient:)`](decimal/init(__format_lenient_)-6fk71~e1eb2b.md).
- Create a parse strategy and call its [`parse(_:)`](parsestrategy/parse(__)~b66df8.md) method on one or more formatted instances.

[`ParseStrategy`](parsestrategy.md) is closely related to [`FormatStyle`](formatstyle.md), which provides the opposite conversion: from data type to formatted representation. To use a parse strategy, you create a [`FormatStyle`](formatstyle.md) to define the representation you expect, then access the style’s `parseStrategy` property to get a strategy instance.

The following example creates a [`Decimal.FormatStyle.Currency`](decimal/formatstyle/currency.md) format style that uses US dollars and US English number-formatting conventions. It then creates a [`Decimal`](decimal.md) instance by providing a formatted string to parse and the format style’s [`parseStrategy`](decimal/formatstyle/currency/parsestrategy.md).

```swift
let style = Decimal.FormatStyle.Currency(code: "USD",
                                         locale: Locale(identifier: "en_US"))
let parsed = try? Decimal("$12,345.67",
                           strategy: style.parseStrategy) // 12345.67
```

## Topics

### Performing parsing

- [`parse(_:)`](parsestrategy/parse(__)~b66df8.md) — Parses a value, using this strategy.

### Commonly-used parsers

- [`fixed(format:timeZone:locale:)`](parsestrategy/fixed(format_timezone_locale_)~2433a8.md) — A fixed-format date parse strategy.
- [`url`](parsestrategy/url.md) — A parse strategy for URLs.
- [`name`](parsestrategy/name.md) — A parse strategy for person name components.

### Commonly-used format styles

- [`dateTime`](parsestrategy/datetime.md) — A default format style for formatting dates.

### Supporting types

- [`ParseInput`](parsestrategy/parseinput.md) — The input type parsed by this strategy.
- [`ParseOutput`](parsestrategy/parseoutput.md) — The output type returned by this strategy.

### Type Properties

- [`http`](parsestrategy/http-5mpzc.md)
- [`http`](parsestrategy/http-6hyig.md)
- [`iso8601`](parsestrategy/iso8601-69scf.md)
- [`iso8601`](parsestrategy/iso8601-8z0au.md) — A style for formatting a date in accordance with the ISO-8601 standard.

## Relationships

### Inherits From

- [`Decodable`](../swift/decodable.md) — A type that can decode itself from an external representation.
- [`Encodable`](../swift/encodable.md) — A type that can encode itself to an external representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.

### Conforming Types

- [`Date.FormatStyle`](date/formatstyle.md) — A structure that creates a locale-appropriate string representation of a date instance and converts strings of dates and times into date instances.
- [`Date.HTTPFormatStyle`](date/httpformatstyle.md) — Options for generating and parsing string representations of dates following the HTTP date format from [RFC 9110 § 5.6.7](https://www.rfc-editor.org/rfc/rfc9110.html#http.date).
- [`Date.ISO8601FormatStyle`](date/iso8601formatstyle.md) — A type that converts between dates and their ISO-8601 string representations.
- [`Date.ParseStrategy`](date/parsestrategy.md) — Options for parsing string representations of dates to create a `Date` instance.
- [`DateComponents.HTTPFormatStyle`](datecomponents/httpformatstyle.md) — Converts `DateComponents` into RFC 9110-compatible “HTTP date” `String`, and parses in the reverse direction. This parser does not do validation on the individual values of the components. An optional date can be created from the result ...
- [`DateComponents.ISO8601FormatStyle`](datecomponents/iso8601formatstyle.md) — Options for generating and parsing string representations of dates following the ISO 8601 standard.
- [`Decimal.ParseStrategy`](decimal/parsestrategy.md) — A parse strategy for creating decimal values from formatted strings.
- [`FloatingPointParseStrategy`](floatingpointparsestrategy.md) — A parse strategy for creating floating-point values from formatted strings.
- [`IntegerParseStrategy`](integerparsestrategy.md) — A parse strategy for creating integer values from formatted strings.
- [`PersonNameComponents.ParseStrategy`](personnamecomponents/parsestrategy.md)
- [`URL.ParseStrategy`](url/parsestrategy.md) — A parse strategy for creating URLs from formatted strings.

## See Also

### Data parsing in Swift

- [`ParseableFormatStyle`](parseableformatstyle.md) — A type that can convert a given input data type into a representation in an output type.
- [`IntegerParseStrategy`](integerparsestrategy.md) — A parse strategy for creating integer values from formatted strings.
- [`FloatingPointParseStrategy`](floatingpointparsestrategy.md) — A parse strategy for creating floating-point values from formatted strings.
- [`Decimal.ParseStrategy`](decimal/parsestrategy.md) — A parse strategy for creating decimal values from formatted strings.
