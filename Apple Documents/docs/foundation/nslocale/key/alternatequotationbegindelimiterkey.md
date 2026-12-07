---
title: "alternateQuotationBeginDelimiterKey"
path: /documentation/foundation/nslocale/key/alternatequotationbegindelimiterkey
url: https://developer.apple.com/documentation/foundation/nslocale/key/alternatequotationbegindelimiterkey
kind: property
module: Foundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# alternateQuotationBeginDelimiterKey

*Type Property*

The alternating begin quotation symbol associated with the locale.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
static let alternateQuotationBeginDelimiterKey: NSLocale.Key
```

## Discussion

The corresponding value is an `NSString` object; for example, `"‘"`, `"‹"`, or `"『"`.

In some locales, when quotations are nested, the quotation characters alternate. Thus, [`quotationBeginDelimiterKey`](quotationbegindelimiterkey.md), then [`alternateQuotationBeginDelimiterKey`](alternatequotationbegindelimiterkey.md), etc.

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
- [`usesMetricSystem`](usesmetricsystem.md) — A flag that indicates whether the locale uses the metric system.
- [`measurementSystem`](measurementsystem.md) — The measurement system associated with the locale.
- [`decimalSeparator`](decimalseparator.md) — The decimal separator associated with the locale.
- [`groupingSeparator`](groupingseparator.md) — The numeric grouping separator associated with the locale.
- [`currencySymbol`](currencysymbol.md) — The currency symbol associated with the locale.
- [`currencyCode`](currencycode.md) — The currency code associated with the locale.
