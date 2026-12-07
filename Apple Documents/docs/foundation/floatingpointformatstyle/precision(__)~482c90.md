---
title: "precision(_:)"
path: /documentation/foundation/floatingpointformatstyle/precision(_:)
url: https://developer.apple.com/documentation/foundation/floatingpointformatstyle/precision(_:)
kind: method
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# precision(_:)

*Instance Method*

Modifies the format style to use the specified precision.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
func precision(_ p: FloatingPointFormatStyle<Value>.Configuration.Precision) -> FloatingPointFormatStyle<Value>
```

## Parameters

- `p`: The precision to apply to the format style.

## Return Value

A floating-point format style modified to use the specified precision.

## Discussion

The [`NumberFormatStyleConfiguration.Precision`](../numberformatstyleconfiguration/precision.md) type lets you specify a fixed number of digits to show for a number’s integer and fractional parts. You can also set a fixed number of significant digits.

The following example creates a default [`FloatingPointFormatStyle`](../floatingpointformatstyle.md) for the `en_US` locale, and a second style that uses a maximum of four significant digits. It then applies each style to an array of floating-point values. The formatting that the modified style applies truncates precision to `0` after the fourth most-significant digit.

```swift
let defaultStyle = FloatingPointFormatStyle<Double>(locale: Locale(identifier: "en_US"))
let precisionStyle = defaultStyle.precision(.significantDigits(1...4))
let nums = [123.1, 1234.1, 12345.1, 123456.1, 1234567.1]
let defaultNums = nums.map { defaultStyle.format($0) } // ["123.1", "1,234.1", "12,345.1", "123,456.1", "1,234,567.1"]
let precisionNums = nums.map { precisionStyle.format($0) } // ["123.1", "1,234", "12,350", "123,500", "1,235,000"]
```

## See Also

### Customizing style behavior

- [`decimalSeparator(strategy:)`](decimalseparator(strategy_)~9c8007.md) — Modifies the format style to use the specified decimal separator display strategy.
- [`grouping(_:)`](grouping(__)~def3e4.md) — Modifies the format style to use the specified grouping.
- [`locale(_:)`](locale(__)~845ef4.md) — Modifies the format style to use the specified locale.
- [`notation(_:)`](notation(__)~25f290.md) — Modifies the format style to use the specified notation.
- [`rounded(rule:increment:)`](rounded(rule_increment_)~db6a4c.md) — Modifies the format style to use the specified rounding rule and increment.
- [`scale(_:)`](scale(__)~b359c4.md) — Modifies the format style to use the specified scale.
- [`sign(strategy:)`](sign(strategy_)~607ec5.md) — Modifies the format style to use the specified sign display strategy for displaying or omitting sign symbols.
- [`FloatingPointFormatStyle.Configuration`](configuration.md) — The type the format style uses for configuration settings.
- [`NumberFormatStyleConfiguration`](../numberformatstyleconfiguration.md) — Configuration settings for formatting numbers of different types.
