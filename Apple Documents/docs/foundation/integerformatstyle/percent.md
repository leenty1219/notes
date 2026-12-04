---
title: "IntegerFormatStyle.Percent"
path: /documentation/foundation/integerformatstyle/percent
url: https://developer.apple.com/documentation/foundation/integerformatstyle/percent
kind: struct
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# IntegerFormatStyle.Percent

*Structure*

A format style that converts between integer percentage values and their textual representations.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
struct Percent
```

## Topics

### Creating an integer percent format style

- [`init(locale:)`](percent/init(locale_)~cee67c.md) — Creates an integer percent format style that uses the given locale.

### Customizing style behavior

- [`decimalSeparator(strategy:)`](percent/decimalseparator(strategy_)~9c8007.md) — Modifies the format style to use the specified decimal separator display strategy.
- [`grouping(_:)`](percent/grouping(__)~def3e4.md) — Modifies the format style to use the specified grouping.
- [`locale(_:)`](percent/locale(__)~845ef4.md) — Modifies the format style to use the specified locale.
- [`notation(_:)`](percent/notation(__)~25f290.md) — Modifies the format style to use the specified notation.
- [`precision(_:)`](percent/precision(__)~482c90.md) — Modifies the format style to use the specified precision.
- [`rounded(rule:increment:)`](percent/rounded(rule_increment_)~db6a4c.md) — Modifies the format style to use the specified rounding rule and increment.
- [`scale(_:)`](percent/scale(__)~b359c4.md) — Modifies the format style to use the specified scale.
- [`sign(strategy:)`](percent/sign(strategy_)~607ec5.md) — Modifies the format style to use the specified sign display strategy.
- [`IntegerFormatStyle.Percent.Configuration`](percent/configuration.md) — The type the format style uses for configuration settings.
- [`NumberFormatStyleConfiguration`](../numberformatstyleconfiguration.md) — Configuration settings for formatting numbers of different types.

### Formatting integer percent values

- [`format(_:)`](percent/format(__)~201f7f.md) — Formats an integer, using this style.

### Creating attributed strings

- [`attributed`](percent/attributed.md) — An attributed format style based on the integer percent format style.
- [`IntegerFormatStyle.Attributed`](attributed-swift.struct.md) — A format style that converts integers into attributed strings.

### Accessing style properties

- [`locale`](percent/locale.md) — The locale of the format style.

### Parsing integer percent values

- [`parseStrategy`](percent/parsestrategy.md) — The parse strategy that this format style uses.

### Locating percent values in regular expressions

- [`consuming(_:startingAt:in:)`](percent/consuming(__startingat_in_)~5e551e.md) — Process the input string within the specified bounds, beginning at the given index, and return the end position (upper bound) of the match and the produced output.

### Default Implementations

- [CustomConsumingRegexComponent Implementations](percent/customconsumingregexcomponent-implementations.md)
- [FormatStyle Implementations](percent/formatstyle-implementations.md)
- [ParseableFormatStyle Implementations](percent/parseableformatstyle-implementations.md)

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

## See Also

### Applying percentage styles for integers

- [`percent`](../formatstyle/percent-cl9k.md) — A style for formatting signed integer types in Swift as a percent representation.
- [`percent`](../formatstyle/percent-9pj79.md) — A style for formatting signed integer types in Swift as a percent representation.
- [`percent`](../formatstyle/percent-7r4rl.md) — A style for formatting 8-bit signed integers as a percent representation.
- [`percent`](../formatstyle/percent-3qjzh.md) — A style for formatting 16-bit signed integers as a percent representation.
- [`percent`](../formatstyle/percent-1f0q.md) — A style for formatting 32-bit signed integers as a percent representation.
- [`percent`](../formatstyle/percent-934se.md) — A style for formatting 64-bit signed integers as a percent representation.
- [`percent`](../formatstyle/percent-8izzv.md) — A style for formatting 8-bit unsigned integers as a percent representation.
- [`percent`](../formatstyle/percent-4kdme.md) — A style for formatting 16-bit unsigned integers as a percent representation.
- [`percent`](../formatstyle/percent-2f11j.md) — A style for formatting 32-bit unsigned integers as a percent representation.
- [`percent`](../formatstyle/percent-8bxla.md) — A style for formatting 64-bit unsigned integers as a percent representation.
