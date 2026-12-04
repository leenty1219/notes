---
title: "unitStyle"
path: /documentation/foundation/measurementformatter/unitstyle
url: https://developer.apple.com/documentation/foundation/measurementformatter/unitstyle
kind: property
module: Foundation
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# unitStyle

*Instance Property*

The unit style.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```swift
var unitStyle: Formatter.UnitStyle { get set }
```

## Discussion

The possible values are [`Formatter.UnitStyle.short`](../formatter/unitstyle/short.md), [`Formatter.UnitStyle.medium`](../formatter/unitstyle/medium.md), and [`Formatter.UnitStyle.long`](../formatter/unitstyle/long.md). The default value is [`Formatter.UnitStyle.medium`](../formatter/unitstyle/medium.md).

## See Also

### Specifying the Format

- [`unitOptions`](unitoptions-swift.property.md) — The options for how the unit is formatted.
- [`MeasurementFormatter.UnitOptions`](unitoptions-swift.struct.md) — Measurement formatter options.
- [`locale`](locale.md) — The locale of the formatter.
- [`numberFormatter`](numberformatter.md) — The number formatter used to format the quantity of a measurement.
