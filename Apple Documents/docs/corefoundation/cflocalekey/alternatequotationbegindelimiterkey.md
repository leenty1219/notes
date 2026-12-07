---
title: "alternateQuotationBeginDelimiterKey"
path: /documentation/corefoundation/cflocalekey/alternatequotationbegindelimiterkey
url: https://developer.apple.com/documentation/corefoundation/cflocalekey/alternatequotationbegindelimiterkey
kind: property
module: Core Foundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# alternateQuotationBeginDelimiterKey

*Type Property*

Specifies the alternating begin quotation symbol associated with the locale. In some locales, when quotations are nested, the quotation characters alternate. Thus, `NSLocaleQuotationBeginDelimiterKey`, then `NSLocaleAlternateQuotationBeginDelimiterKey`, and so on.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
static let alternateQuotationBeginDelimiterKey: CFLocaleKey!
```

## Discussion

The corresponding value is a CFString object.

## See Also

### Constants

- [`identifier`](identifier.md) — Specifies locale identifier.
- [`languageCode`](languagecode.md) — Specifies the locale language code.
- [`countryCode`](countrycode.md) — Specifies the locale country code.
- [`scriptCode`](scriptcode.md) — Specifies the locale script code.
- [`variantCode`](variantcode.md) — Specifies the locale variant code.
- [`exemplarCharacterSet`](exemplarcharacterset.md) — Specifies the locale character set.
- [`calendarIdentifier`](calendaridentifier.md) — Specifies the locale calendar identifier.
- [`calendar`](calendar.md) — Specifies the locale calendar.
- [`collationIdentifier`](collationidentifier.md) — Specifies the locale collation identifier.
- [`usesMetricSystem`](usesmetricsystem.md) — Specifies the whether the locale uses the metric system.
- [`measurementSystem`](measurementsystem.md) — Specifies the measurement system used.
- [`decimalSeparator`](decimalseparator.md) — Specifies the decimal point string.
- [`groupingSeparator`](groupingseparator.md) — Specifies the separator string between groups of digits.
- [`currencySymbol`](currencysymbol.md) — Specifies the currency symbol.
- [`currencyCode`](currencycode.md) — Specifies the locale currency code.
