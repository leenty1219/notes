---
title: "Decimal.FormatStyle"
path: /documentation/foundation/decimal/formatstyle
url: https://developer.apple.com/documentation/foundation/decimal/formatstyle
kind: struct
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# Decimal.FormatStyle

*Structure*

A structure that converts between decimal values and their textual representations.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
struct FormatStyle
```

## Overview

Instances of [`Decimal.FormatStyle`](formatstyle.md) create localized, human-readable text from [`Decimal`](../decimal.md) numbers and parse string representations of numbers into instances of [`Decimal`](../decimal.md).

[`Decimal.FormatStyle`](formatstyle.md) includes two nested types, [`Decimal.FormatStyle.Percent`](formatstyle/percent.md) and [`Decimal.FormatStyle.Currency`](formatstyle/currency.md), for working with percentages and currencies, respectively. Each format style includes a configuration that determines how it represents numeric values, for things like grouping, displaying signs, and variant presentations like scientific notation. [`Decimal.FormatStyle`](formatstyle.md) and [`Decimal.FormatStyle.Percent`](formatstyle/percent.md) include a [`NumberFormatStyleConfiguration`](../numberformatstyleconfiguration.md), and [`Decimal.FormatStyle.Currency`](formatstyle/currency.md) includes a [`CurrencyFormatStyleConfiguration`](../currencyformatstyleconfiguration.md). You can customize numeric formatting for a style by adjusting its backing configuration. The system automatically caches unique configurations of a format style to enhance performance.

> **Note**
>
>  Foundation provides other format style types for working with the numeric types that the Swift standard library defines. [`IntegerFormatStyle`](../integerformatstyle.md) works with types that conform to [`BinaryInteger`](../../swift/binaryinteger.md), and [`FloatingPointFormatStyle`](../floatingpointformatstyle.md) works with types that conform to [`BinaryFloatingPoint`](../../swift/binaryfloatingpoint.md).

### Formatting decimal values

Use the [`formatted()`](formatted().md) method to create a string representation of a decimal value using the default [`Decimal.FormatStyle`](formatstyle.md) configuration:

```swift
let formattedDefault = Decimal(12345.67).formatted()
// formattedDefault is "12,345.67" in en_US locale.
// Other locales may use different separator and grouping behavior.
```

You can specify a format style by providing an argument to the [`formatted(_:)`](formatted(__)~a4aaa2.md) method. The following example shows the decimal `0.1` represented in each of the available styles in the `en_US` locale:

```swift
let number: Decimal = 0.1

let formattedNumber = number.formatted(.number)
// formattedNumber is "0.1"

let formattedPercent = number.formatted(.percent)
// formattedPercent is "10%"

let formattedCurrency = number.formatted(.currency(code: "USD"))
// formattedCurrency is "$0.10"
```

Each style provides methods for updating its numeric configuration, including the number of significant digits, grouping length, and more. You can specify a numeric configuration by calling as many of these methods as you need in any order you choose. The following example shows the same number with default and custom configurations:

```swift
let exampleNumber: Decimal = 125000.12

let defaultFormatting = exampleNumber.formatted(.number)
// defaultFormatting is "125 000,12" for the "fr_FR" locale
// defaultFormatting is "125,000.12" for the "en_US" locale

let customFormatting = exampleNumber.formatted(
    .number
    .grouping(.never)
    .sign(strategy: .always()))
// customFormatting is "+125000.12"
```

### Creating a decimal format style instance

The previous examples use static instances like [`number`](../formatstyle/number-3luf2.md) to create format styles within the call to the [`formatted(_:)`](formatted(__)~a4aaa2.md) method. You can also create a [`Decimal.FormatStyle`](formatstyle.md) instance and use it to repeatedly format different values by using the [`format(_:)`](formatstyle/format(__)~201f7f.md) method, as shown here:

```swift
let percentFormatStyle = Decimal.FormatStyle.Percent()

percentFormatStyle.format(0.5) // "50%"
percentFormatStyle.format(0.855) // "85.5%"
percentFormatStyle.format(1.0) // "100%"
```

### Parsing decimal values

You can use [`Decimal.FormatStyle`](formatstyle.md) to parse strings into decimal values. You can define the format style within the type’s initializer or pass in a format style created outside the function. The following demonstrates both approaches:

```swift
let price = try? Decimal("$3,500.63",
                         format: .currency(code: "USD")) // 3500.63

let priceFormatStyle = Decimal.FormatStyle.Currency(code: "USD")
let salePrice = try? Decimal("$731.67",
                             format: priceFormatStyle) // 731.67
```

### Matching regular expressions

Along with parsing numeric values in strings, you can use the Swift regular expression domain-specific language to match and capture numeric substrings. The following example defines a currency format style to match and capture a currency value using US dollars and `en_US` numeric conventions. The rest of the regular expression ignores any characters prior to a `": "` sequence that precedes the currency substring.

```swift
import RegexBuilder
let source = "Payment due: $49,525.99"
let matcher = Regex {
    OneOrMore(.any)
    ": "
    Capture {
        One(.localizedCurrency(code:Locale.Currency("USD"),
                               locale:Locale(identifier: "en_US")))
    }
}
let match = source.firstMatch(of: matcher)
let localizedDecimal = match?.1 // 49525.99
```

## Topics

### Creating a decimal format style

- [`init(locale:)`](formatstyle/init(locale_)~cee67c.md) — Creates a decimal format style that uses the given locale.

### Formatting decimal values

- [`format(_:)`](formatstyle/format(__)~201f7f.md) — Formats a decimal value using this style.

### Customizing style behavior

- [`decimalSeparator(strategy:)`](formatstyle/decimalseparator(strategy_)~9c8007.md) — Modifies the format style to use the specified decimal separator display strategy.
- [`grouping(_:)`](formatstyle/grouping(__)~def3e4.md) — Modifies the format style to use the specified grouping.
- [`locale(_:)`](formatstyle/locale(__)~845ef4.md) — Modifies the format style to use the specified locale.
- [`notation(_:)`](formatstyle/notation(__)~25f290.md) — Modifies the format style to use the specified notation.
- [`precision(_:)`](formatstyle/precision(__)~482c90.md) — Modifies the format style to use the specified precision.
- [`rounded(rule:increment:)`](formatstyle/rounded(rule_increment_)~db6a4c.md) — Modifies the format style to use the specified rounding rule and increment.
- [`scale(_:)`](formatstyle/scale(__)~b359c4.md) — Modifies the format style to use the specified scale.
- [`sign(strategy:)`](formatstyle/sign(strategy_)~607ec5.md) — Modifies the format style to use the specified sign display strategy for displaying or omitting sign symbols.
- [`Decimal.FormatStyle.Configuration`](formatstyle/configuration.md) — The type the format style uses for configuration settings.
- [`NumberFormatStyleConfiguration`](../numberformatstyleconfiguration.md) — Configuration settings for formatting numbers of different types.

### Accesssing style locale

- [`locale`](formatstyle/locale.md) — The locale of the format style.

### Applying currency styles

- [`Decimal.FormatStyle.Currency`](formatstyle/currency.md) — A format style that converts between decimal currency values and their textual representations.

### Applying measurement styles

- [`Measurement.FormatStyle`](../measurement/formatstyle.md) — A type that provides localized representations of measurements.

### Creating attributed strings

- [`attributed`](formatstyle/attributed-swift.property.md) — An attributed format style based on the decimal format style.
- [`Decimal.FormatStyle.Attributed`](formatstyle/attributed-swift.struct.md) — A format style that converts integers into attributed strings.

### Parsing decimals

- [`parseStrategy`](formatstyle/parsestrategy.md) — The parse strategy that this format style uses.
- [`Decimal.ParseStrategy`](parsestrategy.md) — A parse strategy for creating decimal values from formatted strings.

### Locating decimals with regular expressions

- [`consuming(_:startingAt:in:)`](formatstyle/consuming(__startingat_in_)~5e551e.md) — Process the input string within the specified bounds, beginning at the given index, and return the end position (upper bound) of the match and the produced output.

### Supporting types

- [`Decimal.FormatStyle.Currency`](formatstyle/currency.md) — A format style that converts between decimal currency values and their textual representations.
- [`Decimal.FormatStyle.Percent`](formatstyle/percent.md) — A format style that converts between decimal percentage values and their textual representations.

### Default Implementations

- [CustomConsumingRegexComponent Implementations](formatstyle/customconsumingregexcomponent-implementations.md)
- [ParseableFormatStyle Implementations](formatstyle/parseableformatstyle-implementations.md)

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

### Data formatting in Swift

- [Language Introspector](../language-introspector.md) — Converts data into human-readable text using formatters and locales.
- [`FormatStyle`](../formatstyle.md) — A type that converts a given data type into a representation in another type, such as a string.
- [`IntegerFormatStyle`](../integerformatstyle.md) — A structure that converts between integer values and their textual representations.
- [`FloatingPointFormatStyle`](../floatingpointformatstyle.md) — A structure that converts between floating-point values and their textual representations.
- [`ListFormatStyle`](../listformatstyle.md) — A type that formats lists of items with a separator and conjunction appropriate for a given locale.
- [`StringStyle`](../stringstyle.md)
- [`URL.FormatStyle`](../url/formatstyle.md) — A structure that converts between URL instances and their textual representations.
- [`FormatStyleCapitalizationContext`](../formatstylecapitalizationcontext.md) — The capitalization formatting context used when formatting dates and times.
- [Format Style Configurations](../format-style-configurations.md) — Behaviors for traits like numeric precision, rounding, and scale, used for formatting and parsing numeric values.
