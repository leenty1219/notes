---
title: "locale"
path: /documentation/foundation/measurementformatter/locale
url: https://developer.apple.com/documentation/foundation/measurementformatter/locale
kind: property
module: Foundation
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# locale

*Instance Property*

The locale of the formatter.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```swift
var locale: Locale! { get set }
```

## Discussion

If unspecified, an [`NSLocale`](../nslocale.md) object representing the current system locale is used.

## See Also

### Specifying the Format

- [`unitOptions`](unitoptions-swift.property.md) — The options for how the unit is formatted.
- [`MeasurementFormatter.UnitOptions`](unitoptions-swift.struct.md) — Measurement formatter options.
- [`unitStyle`](unitstyle.md) — The unit style.
- [`numberFormatter`](numberformatter.md) — The number formatter used to format the quantity of a measurement.
