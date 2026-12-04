---
title: "FloatingPointFormatStyle.Currency"
path: /documentation/foundation/floatingpointformatstyle/currency
url: https://developer.apple.com/documentation/foundation/floatingpointformatstyle/currency
kind: struct
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# FloatingPointFormatStyle.Currency

*Structure*

A format style that converts between floating-point currency values and their textual representations.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
struct Currency
```

## Topics

### Creating a floating-point currency style

- [`init(code:locale:)`](currency/init(code_locale_)~44bcde.md) — Creates a floating-point currency format style that uses the given currency code and locale.

### Customizing style behavior

- [`decimalSeparator(strategy:)`](currency/decimalseparator(strategy_)~9c8007.md) — Modifies the format style to use the specified decimal separator display strategy.
- [`grouping(_:)`](currency/grouping(__)~def3e4.md) — Modifies the format style to use the specified grouping.
- [`locale(_:)`](currency/locale(__)~845ef4.md) — Modifies the format style to use the specified locale.
- [`precision(_:)`](currency/precision(__)~482c90.md) — Modifies the format style to use the specified precision.
- [`presentation(_:)`](currency/presentation(__)~bb6bfa.md) — Modifies the format style to use the specified presentation.
- [`rounded(rule:increment:)`](currency/rounded(rule_increment_)~db6a4c.md) — Modifies the format style to use the specified rounding rule and increment.
- [`scale(_:)`](currency/scale(__)~b359c4.md) — Modifies the format style to use the specified scale.
- [`sign(strategy:)`](currency/sign(strategy_)~607ec5.md) — Modifies the format style to use the specified sign display strategy.
- [`FloatingPointFormatStyle.Currency.Configuration`](currency/configuration.md) — The type the format style uses for configuration settings.
- [`CurrencyFormatStyleConfiguration`](../currencyformatstyleconfiguration.md) — Configuration settings for formatting currency values.

### Formatting floating-point currency values

- [`format(_:)`](currency/format(__)~201f7f.md) — Formats a floating-point value, using this style.

### Creating attributed strings

- [`attributed`](currency/attributed.md) — An attributed format style based on the floating-point currency format style.
- [`FloatingPointFormatStyle.Attributed`](attributed-swift.struct.md) — A format style that converts integers into attributed strings.

### Accessing style properties

- [`currencyCode`](currency/currencycode.md) — The currency code this format style uses.
- [`locale`](currency/locale.md) — The locale of the format style.

### Applying measurement styles

- [`Measurement.FormatStyle`](../measurement/formatstyle.md) — A type that provides localized representations of measurements.

### Applying list styles

- [`ListFormatStyle`](../listformatstyle.md) — A type that formats lists of items with a separator and conjunction appropriate for a given locale.

### Parsing floating-point currency values

- [`parseStrategy`](currency/parsestrategy.md) — The parse strategy that this format style uses.

### Locating currency values in regular expressions

- [`consuming(_:startingAt:in:)`](currency/consuming(__startingat_in_)~5e551e.md) — Process the input string within the specified bounds, beginning at the given index, and return the end position (upper bound) of the match and the produced output.

### Instance Methods

- [`notation(_:)`](currency/notation(__)~25f290.md) — Modifies the format style to use the specified notation.

### Default Implementations

- [CustomConsumingRegexComponent Implementations](currency/customconsumingregexcomponent-implementations.md)
- [FormatStyle Implementations](currency/formatstyle-implementations.md)
- [ParseableFormatStyle Implementations](currency/parseableformatstyle-implementations.md)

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
- [`ParseableFormatStyle`](../parseableformatstyle.md) — A type that can convert a given input data type into a representation in an output type.
- [`RegexComponent`](../../swift/regexcomponent.md) — A type that represents a regular expression.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
