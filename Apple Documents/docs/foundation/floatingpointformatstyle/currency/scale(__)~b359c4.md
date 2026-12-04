---
title: "scale(_:)"
path: /documentation/foundation/floatingpointformatstyle/currency/scale(_:)
url: https://developer.apple.com/documentation/foundation/floatingpointformatstyle/currency/scale(_:)
kind: method
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# scale(_:)

*Instance Method*

Modifies the format style to use the specified scale.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
func scale(_ multiplicand: Double) -> FloatingPointFormatStyle<Value>.Currency
```

## Parameters

- `multiplicand`: The multiplicand to apply to the format style.

## Return Value

A floating-point format style modified to use the specified scale.

## See Also

### Customizing style behavior

- [`decimalSeparator(strategy:)`](decimalseparator(strategy_)~9c8007.md) — Modifies the format style to use the specified decimal separator display strategy.
- [`grouping(_:)`](grouping(__)~def3e4.md) — Modifies the format style to use the specified grouping.
- [`locale(_:)`](locale(__)~845ef4.md) — Modifies the format style to use the specified locale.
- [`precision(_:)`](precision(__)~482c90.md) — Modifies the format style to use the specified precision.
- [`presentation(_:)`](presentation(__)~bb6bfa.md) — Modifies the format style to use the specified presentation.
- [`rounded(rule:increment:)`](rounded(rule_increment_)~db6a4c.md) — Modifies the format style to use the specified rounding rule and increment.
- [`sign(strategy:)`](sign(strategy_)~607ec5.md) — Modifies the format style to use the specified sign display strategy.
- [`FloatingPointFormatStyle.Currency.Configuration`](configuration.md) — The type the format style uses for configuration settings.
- [`CurrencyFormatStyleConfiguration`](../../currencyformatstyleconfiguration.md) — Configuration settings for formatting currency values.
