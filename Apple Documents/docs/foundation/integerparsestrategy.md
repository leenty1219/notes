---
title: "IntegerParseStrategy"
path: /documentation/foundation/integerparsestrategy
url: https://developer.apple.com/documentation/foundation/integerparsestrategy
kind: struct
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# IntegerParseStrategy

*Structure*

A parse strategy for creating integer values from formatted strings.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
struct IntegerParseStrategy<Format> where Format : FormatStyle, Format.FormatInput : BinaryInteger
```

## Overview

Create an explicit [`IntegerParseStrategy`](integerparsestrategy.md) to parse multiple strings according to the same parse strategy. In the following example, `usCurrencyStrategy` is an [`IntegerParseStrategy`](integerparsestrategy.md) that uses US dollars and the `en_US` locale’s conventions for number formatting. The example then uses this strategy to parse an array of strings, some of which represent valid US currency values.

```swift
let usCurrencyStrategy: IntegerParseStrategy =
    IntegerFormatStyle<Int>.Currency(code: "USD",
                                     locale: Locale(identifier: "en_US"))
    .parseStrategy
let currencyValues = ["$100", "$1,000", "$10,000", "€100"]
let parsedValues = currencyValues.map { try? usCurrencyStrategy.parse($0) } // [Optional(100), Optional(1000), Optional(10000), nil]
```

You don’t need to instantiate a parse strategy variable to parse a single string. Instead, use the [`BinaryInteger`](../swift/binaryinteger.md) initializers that take a source [`String`](../swift/string.md) and a `format` parameter to parse the string according to the provided [`FormatStyle`](formatstyle.md). The following example parses a string that represents a currency value in US dollars.

```swift
let formattedUSDollars = "$1,234"
let parsedUSDollars = try? Int(formattedUSDollars, format: .currency(code: "USD")
    .locale(Locale(identifier: "en_US"))) // 1234
```

## Topics

### Creating an integer parse strategy

- [`init(format:lenient:)`](integerparsestrategy/init(format_lenient_)-124xn~42bb2f.md) — Creates a parse strategy instance using the specified integer format style.
- [`init(format:lenient:)`](integerparsestrategy/init(format_lenient_)-7tox3~9f7b2f.md) — Creates a parse strategy instance using the specified integer currency format style.
- [`init(format:lenient:)`](integerparsestrategy/init(format_lenient_)-3gbvo~c46db7.md) — Creates a parse strategy instance using the specified integer percentage format style.

### Parsing strings

- [`parse(_:)`](integerparsestrategy/parse(__)~b66df8.md) — Parses an integer string in accordance with this strategy and returns the parsed value.

### Accessing strategy properties

- [`formatStyle`](integerparsestrategy/formatstyle.md) — The format style this strategy uses when parsing strings.
- [`lenient`](integerparsestrategy/lenient.md) — A Boolean value that indicates whether parsing allows any discrepencies in the expected format.

### Default Implementations

- [ParseStrategy Implementations](integerparsestrategy/parsestrategy-implementations.md)

## Relationships

### Conforms To

- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`Decodable`](../swift/decodable.md) — A type that can decode itself from an external representation.
- [`Encodable`](../swift/encodable.md) — A type that can encode itself to an external representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`ParseStrategy`](parsestrategy.md) — A type that parses an input representation, such as a formatted string, into a provided data type.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Data parsing in Swift

- [`ParseableFormatStyle`](parseableformatstyle.md) — A type that can convert a given input data type into a representation in an output type.
- [`ParseStrategy`](parsestrategy.md) — A type that parses an input representation, such as a formatted string, into a provided data type.
- [`FloatingPointParseStrategy`](floatingpointparsestrategy.md) — A parse strategy for creating floating-point values from formatted strings.
- [`Decimal.ParseStrategy`](decimal/parsestrategy.md) — A parse strategy for creating decimal values from formatted strings.
