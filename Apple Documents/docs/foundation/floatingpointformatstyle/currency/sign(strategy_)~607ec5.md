---
title: "sign(strategy:)"
path: /documentation/foundation/floatingpointformatstyle/currency/sign(strategy:)
url: https://developer.apple.com/documentation/foundation/floatingpointformatstyle/currency/sign(strategy:)
kind: method
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# sign(strategy:)

*Instance Method*

Modifies the format style to use the specified sign display strategy.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
func sign(strategy: FloatingPointFormatStyle<Value>.Currency.Configuration.SignDisplayStrategy) -> FloatingPointFormatStyle<Value>.Currency
```

## Parameters

- `strategy`: The sign display strategy to apply to the format style.

## Return Value

A floating-point format style modified to use the specified sign display strategy.

## See Also

### Customizing style behavior

- [`decimalSeparator(strategy:)`](decimalseparator(strategy_)~9c8007.md) — Modifies the format style to use the specified decimal separator display strategy.
- [`grouping(_:)`](grouping(__)~def3e4.md) — Modifies the format style to use the specified grouping.
- [`locale(_:)`](locale(__)~845ef4.md) — Modifies the format style to use the specified locale.
- [`precision(_:)`](precision(__)~482c90.md) — Modifies the format style to use the specified precision.
- [`presentation(_:)`](presentation(__)~bb6bfa.md) — Modifies the format style to use the specified presentation.
- [`rounded(rule:increment:)`](rounded(rule_increment_)~db6a4c.md) — Modifies the format style to use the specified rounding rule and increment.
- [`scale(_:)`](scale(__)~b359c4.md) — Modifies the format style to use the specified scale.
- [`FloatingPointFormatStyle.Currency.Configuration`](configuration.md) — The type the format style uses for configuration settings.
- [`CurrencyFormatStyleConfiguration`](../../currencyformatstyleconfiguration.md) — Configuration settings for formatting currency values.
