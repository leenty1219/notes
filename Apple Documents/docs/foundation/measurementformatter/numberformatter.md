---
title: "numberFormatter"
path: /documentation/foundation/measurementformatter/numberformatter
url: https://developer.apple.com/documentation/foundation/measurementformatter/numberformatter
kind: property
module: Foundation
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# numberFormatter

*Instance Property*

The number formatter used to format the quantity of a measurement.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```swift
@NSCopying var numberFormatter: NumberFormatter! { get set }
```

## Discussion

If unspecified, an [`NumberFormatter`](../numberformatter.md) object with [`NumberFormatter.Style.decimal`](../numberformatter/style/decimal.md) style is used.

## See Also

### Specifying the Format

- [`unitOptions`](unitoptions-swift.property.md) — The options for how the unit is formatted.
- [`MeasurementFormatter.UnitOptions`](unitoptions-swift.struct.md) — Measurement formatter options.
- [`unitStyle`](unitstyle.md) — The unit style.
- [`locale`](locale.md) — The locale of the formatter.
