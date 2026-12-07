---
title: "locale(_:)"
path: /documentation/foundation/decimal/formatstyle/locale(_:)
url: https://developer.apple.com/documentation/foundation/decimal/formatstyle/locale(_:)
kind: method
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# locale(_:)

*Instance Method*

Modifies the format style to use the specified locale.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
func locale(_ locale: Locale) -> Decimal.FormatStyle
```

## Parameters

- `locale`: The locale to apply to the format style.

## Return Value

A decimal format style modified to use the provided locale.

## Discussion

Use this modifier to change the locale that an existing format style uses. To instead determine the locale that this format style uses, use the [`locale`](locale.md) property.

The following example creates a default [`Decimal.FormatStyle`](../formatstyle.md) for the `en_US` locale, and applies the [`notation(_:)`](notation(__)~25f290.md) modifier to use compact name notation. Next, the sample creates a second style based on this, but that uses the German (`DE`) locale. It then applies each style to an array of decimal values.

```swift
let compactStyle = Decimal.FormatStyle(locale: Locale(identifier: "en_US"))
    .notation(.compactName)
let germanStyle = compactStyle.locale(Locale(identifier: "DE"))
let nums: [Decimal] = [100, 1000, 10000, 100000, 1000000]
let enUSCompactNums = nums.map { compactStyle.format($0) } // ["100", "1K", "10K", "100K", "1M"]
let deCompactNums = nums.map { germanStyle.format($0) } // ["100", "1000", "10.000", "100.000", "1 Mio."]
```

## See Also

### Customizing style behavior

- [`decimalSeparator(strategy:)`](decimalseparator(strategy_)~9c8007.md) — Modifies the format style to use the specified decimal separator display strategy.
- [`grouping(_:)`](grouping(__)~def3e4.md) — Modifies the format style to use the specified grouping.
- [`notation(_:)`](notation(__)~25f290.md) — Modifies the format style to use the specified notation.
- [`precision(_:)`](precision(__)~482c90.md) — Modifies the format style to use the specified precision.
- [`rounded(rule:increment:)`](rounded(rule_increment_)~db6a4c.md) — Modifies the format style to use the specified rounding rule and increment.
- [`scale(_:)`](scale(__)~b359c4.md) — Modifies the format style to use the specified scale.
- [`sign(strategy:)`](sign(strategy_)~607ec5.md) — Modifies the format style to use the specified sign display strategy for displaying or omitting sign symbols.
- [`Decimal.FormatStyle.Configuration`](configuration.md) — The type the format style uses for configuration settings.
- [`NumberFormatStyleConfiguration`](../../numberformatstyleconfiguration.md) — Configuration settings for formatting numbers of different types.
