---
title: "usesMetricSystem"
path: /documentation/foundation/nslocale/key/usesmetricsystem
url: https://developer.apple.com/documentation/foundation/nslocale/key/usesmetricsystem
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# usesMetricSystem

*Type Property*

A flag that indicates whether the locale uses the metric system.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
static let usesMetricSystem: NSLocale.Key
```

## Discussion

The corresponding value is a `NSNumber` object containing a Boolean value. If the value is [`false`](../../../swift/false.md), you can typically assume American measurement units (for example, the statute mile).

## See Also

### Keys

- [`identifier`](identifier.md) — The locale identifier.
- [`countryCode`](countrycode.md) — The locale country or region code.
- [`languageCode`](languagecode.md) — The locale language code.
- [`scriptCode`](scriptcode.md) — The locale script code.
- [`variantCode`](variantcode.md) — The locale variant code.
- [`exemplarCharacterSet`](exemplarcharacterset.md) — The exemplar character set for the locale.
- [`calendar`](calendar.md) — The calendar associated with the locale.
- [`collationIdentifier`](collationidentifier.md) — The collation associated with the locale.
- [`collatorIdentifier`](collatoridentifier.md) — The collation identifier for the locale.
- [`measurementSystem`](measurementsystem.md) — The measurement system associated with the locale.
- [`decimalSeparator`](decimalseparator.md) — The decimal separator associated with the locale.
- [`groupingSeparator`](groupingseparator.md) — The numeric grouping separator associated with the locale.
- [`currencySymbol`](currencysymbol.md) — The currency symbol associated with the locale.
- [`currencyCode`](currencycode.md) — The currency code associated with the locale.
- [`quotationEndDelimiterKey`](quotationenddelimiterkey.md) — The end quotation symbol associated with the locale.
