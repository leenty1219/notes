---
title: "precision(_:)"
path: /documentation/foundation/integerformatstyle/currency/precision(_:)
url: https://developer.apple.com/documentation/foundation/integerformatstyle/currency/precision(_:)
kind: method
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# precision(_:)

*Instance Method*

Modifies the format style to use the specified precision.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
func precision(_ p: IntegerFormatStyle<Value>.Currency.Configuration.Precision) -> IntegerFormatStyle<Value>.Currency
```

## Parameters

- `p`: The precision to apply to the format style.

## Return Value

An integer currency format style modified to use the specified precision.

## Discussion

The [`NumberFormatStyleConfiguration.Precision`](../../numberformatstyleconfiguration/precision.md) type lets you specify a fixed number of digits to show for a number’s integer and fractional part, although [`IntegerFormatStyle.Currency`](../currency.md) only uses the former. You can also set a fixed number of significant digits.

## See Also

### Customizing style behavior

- [`decimalSeparator(strategy:)`](decimalseparator(strategy_)~9c8007.md) — Modifies the format style to use the specified decimal separator display strategy.
- [`grouping(_:)`](grouping(__)~def3e4.md) — Modifies the format style to use the specified grouping.
- [`locale(_:)`](locale(__)~845ef4.md) — Modifies the format style to use the specified locale.
- [`presentation(_:)`](presentation(__)~bb6bfa.md) — Modifies the format style to use the specified presentation.
- [`rounded(rule:increment:)`](rounded(rule_increment_)~db6a4c.md) — Modifies the format style to use the specified rounding rule and increment.
- [`scale(_:)`](scale(__)~b359c4.md) — Modifies the format style to use the specified scale.
- [`sign(strategy:)`](sign(strategy_)~607ec5.md) — Modifies the format style to use the specified sign display strategy.
- [`IntegerFormatStyle.Currency.Configuration`](configuration.md) — The type the format style uses for configuration settings.
- [`CurrencyFormatStyleConfiguration`](../../currencyformatstyleconfiguration.md) — Configuration settings for formatting currency values.
