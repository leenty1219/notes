---
title: "ParseableFormatStyle"
path: /documentation/foundation/parseableformatstyle
url: https://developer.apple.com/documentation/foundation/parseableformatstyle
kind: protocol
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# ParseableFormatStyle

*Protocol*

A type that can convert a given input data type into a representation in an output type.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
protocol ParseableFormatStyle : FormatStyle
```

## Topics

### Declaring Parse Strategy

- [`parseStrategy`](parseableformatstyle/parsestrategy.md) — A `ParseStrategy` that can be used to parse this `FormatStyle`’s output
- [`Strategy`](parseableformatstyle/strategy.md)

### Type Properties

- [`http`](parseableformatstyle/http-6qda5.md)
- [`http`](parseableformatstyle/http-yfpc.md)
- [`iso8601`](parseableformatstyle/iso8601-41vzo.md)
- [`iso8601`](parseableformatstyle/iso8601-55wjm.md)

### Type Methods

- [`currency(code:)`](parseableformatstyle/currency(code_)~49c13f.md)

### Default Implementations

- [FormatStyle Implementations](parseableformatstyle/formatstyle-implementations.md)

## Relationships

### Inherits From

- [`Decodable`](../swift/decodable.md) — A type that can decode itself from an external representation.
- [`Encodable`](../swift/encodable.md) — A type that can encode itself to an external representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`FormatStyle`](formatstyle.md) — A type that converts a given data type into a representation in another type, such as a string.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.

### Conforming Types

- [`Date.FormatStyle`](date/formatstyle.md) — A structure that creates a locale-appropriate string representation of a date instance and converts strings of dates and times into date instances.
- [`Date.HTTPFormatStyle`](date/httpformatstyle.md) — Options for generating and parsing string representations of dates following the HTTP date format from [RFC 9110 § 5.6.7](https://www.rfc-editor.org/rfc/rfc9110.html#http.date).
- [`Date.ISO8601FormatStyle`](date/iso8601formatstyle.md) — A type that converts between dates and their ISO-8601 string representations.
- [`Date.VerbatimFormatStyle`](date/verbatimformatstyle.md) — A style that formats a date with an explicitly-specified style.
- [`DateComponents.HTTPFormatStyle`](datecomponents/httpformatstyle.md) — Converts `DateComponents` into RFC 9110-compatible “HTTP date” `String`, and parses in the reverse direction. This parser does not do validation on the individual values of the components. An optional date can be created from the result ...
- [`DateComponents.ISO8601FormatStyle`](datecomponents/iso8601formatstyle.md) — Options for generating and parsing string representations of dates following the ISO 8601 standard.
- [`Decimal.FormatStyle`](decimal/formatstyle.md) — A structure that converts between decimal values and their textual representations.
- [`Decimal.FormatStyle.Currency`](decimal/formatstyle/currency.md) — A format style that converts between decimal currency values and their textual representations.
- [`Decimal.FormatStyle.Percent`](decimal/formatstyle/percent.md) — A format style that converts between decimal percentage values and their textual representations.
- [`FloatingPointFormatStyle`](floatingpointformatstyle.md) — A structure that converts between floating-point values and their textual representations.
- [`FloatingPointFormatStyle.Currency`](floatingpointformatstyle/currency.md) — A format style that converts between floating-point currency values and their textual representations.
- [`FloatingPointFormatStyle.Percent`](floatingpointformatstyle/percent.md) — A format style that converts between floating-point percentage values and their textual representations.
- [`IntegerFormatStyle`](integerformatstyle.md) — A structure that converts between integer values and their textual representations.
- [`IntegerFormatStyle.Currency`](integerformatstyle/currency.md) — A format style that converts between integer currency values and their textual representations.
- [`IntegerFormatStyle.Percent`](integerformatstyle/percent.md) — A format style that converts between integer percentage values and their textual representations.
- [`PersonNameComponents.FormatStyle`](personnamecomponents/formatstyle.md) — A type used to format a person’s name with a style appropriate for the given locale.
- [`URL.FormatStyle`](url/formatstyle.md) — A structure that converts between URL instances and their textual representations.

## See Also

### Data parsing in Swift

- [`ParseStrategy`](parsestrategy.md) — A type that parses an input representation, such as a formatted string, into a provided data type.
- [`IntegerParseStrategy`](integerparsestrategy.md) — A parse strategy for creating integer values from formatted strings.
- [`FloatingPointParseStrategy`](floatingpointparsestrategy.md) — A parse strategy for creating floating-point values from formatted strings.
- [`Decimal.ParseStrategy`](decimal/parsestrategy.md) — A parse strategy for creating decimal values from formatted strings.
