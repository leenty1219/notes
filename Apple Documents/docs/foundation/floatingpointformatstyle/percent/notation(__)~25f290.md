---
title: "notation(_:)"
path: /documentation/foundation/floatingpointformatstyle/percent/notation(_:)
url: https://developer.apple.com/documentation/foundation/floatingpointformatstyle/percent/notation(_:)
kind: method
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# notation(_:)

*Instance Method*

Modifies the format style to use the specified notation.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
func notation(_ notation: FloatingPointFormatStyle<Value>.Percent.Configuration.Notation) -> FloatingPointFormatStyle<Value>.Percent
```

## Parameters

- `notation`: The notation to apply to the format style.

## Return Value

A floating-point percent format style modified to use the specified notation.

## See Also

### Customizing style behavior

- [`decimalSeparator(strategy:)`](decimalseparator(strategy_)~9c8007.md) — Modifies the format style to use the specified decimal separator display strategy.
- [`grouping(_:)`](grouping(__)~def3e4.md) — Modifies the format style to use the specified grouping.
- [`locale(_:)`](locale(__)~845ef4.md) — Modifies the format style to use the specified locale.
- [`precision(_:)`](precision(__)~482c90.md) — Modifies the format style to use the specified precision.
- [`rounded(rule:increment:)`](rounded(rule_increment_)~db6a4c.md) — Modifies the format style to use the specified rounding rule and increment.
- [`scale(_:)`](scale(__)~b359c4.md) — Modifies the format style to use the specified scale.
- [`sign(strategy:)`](sign(strategy_)~607ec5.md) — Modifies the format style to use the specified sign display strategy.
- [`FloatingPointFormatStyle.Percent.Configuration`](configuration.md) — The type the format style uses for configuration settings.
- [`NumberFormatStyleConfiguration`](../../numberformatstyleconfiguration.md) — Configuration settings for formatting numbers of different types.
