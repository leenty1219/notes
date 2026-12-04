---
title: "decimalSeparator(strategy:)"
path: /documentation/foundation/floatingpointformatstyle/decimalseparator(strategy:)
url: https://developer.apple.com/documentation/foundation/floatingpointformatstyle/decimalseparator(strategy:)
kind: method
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# decimalSeparator(strategy:)

*Instance Method*

Modifies the format style to use the specified decimal separator display strategy.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
func decimalSeparator(strategy: FloatingPointFormatStyle<Value>.Configuration.DecimalSeparatorDisplayStrategy) -> FloatingPointFormatStyle<Value>
```

## Parameters

- `strategy`: The decimal separator display strategy to apply to the format style.

## Return Value

A floating-point format style modified to use the specified decimal separator display strategy.

## Discussion

The following example creates a default [`FloatingPointFormatStyle`](../floatingpointformatstyle.md) for the `en_US` locale, and a second style that uses the [`always`](../numberformatstyleconfiguration/decimalseparatordisplaystrategy/always.md) strategy. It then applies each style to an array of floating-point values that don’t have a fractional part. The formatting that the modified style applies adds a trailing decimal separator in all cases.

```swift
let defaultStyle = FloatingPointFormatStyle<Double>(locale: Locale(identifier: "en_US"))
let alwaysStyle = defaultStyle.decimalSeparator(strategy: .always)
let nums = [100.0, 1000.0, 10000.0, 100000.0, 1000000.0]
let defaultNums = nums.map { defaultStyle.format($0) } // ["100", "1,000", "10,000", "100,000", "1,000,000"]
let alwaysNums = nums.map { alwaysStyle.format($0) } // ["100.", "1,000.", "10,000.", "100,000.", "1,000,000."]

```

## See Also

### Customizing style behavior

- [`grouping(_:)`](grouping(__)~def3e4.md) — Modifies the format style to use the specified grouping.
- [`locale(_:)`](locale(__)~845ef4.md) — Modifies the format style to use the specified locale.
- [`notation(_:)`](notation(__)~25f290.md) — Modifies the format style to use the specified notation.
- [`precision(_:)`](precision(__)~482c90.md) — Modifies the format style to use the specified precision.
- [`rounded(rule:increment:)`](rounded(rule_increment_)~db6a4c.md) — Modifies the format style to use the specified rounding rule and increment.
- [`scale(_:)`](scale(__)~b359c4.md) — Modifies the format style to use the specified scale.
- [`sign(strategy:)`](sign(strategy_)~607ec5.md) — Modifies the format style to use the specified sign display strategy for displaying or omitting sign symbols.
- [`FloatingPointFormatStyle.Configuration`](configuration.md) — The type the format style uses for configuration settings.
- [`NumberFormatStyleConfiguration`](../numberformatstyleconfiguration.md) — Configuration settings for formatting numbers of different types.
