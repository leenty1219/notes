---
title: "variantCode"
path: /documentation/corefoundation/cflocalekey/variantcode
url: https://developer.apple.com/documentation/corefoundation/cflocalekey/variantcode
kind: property
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# variantCode

*Type Property*

Specifies the locale variant code.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
static let variantCode: CFLocaleKey!
```

## Discussion

The corresponding value is a CFString containing the variant name. The variant code is arbitrary and application-specific. ICU adds “`_EURO`”  to its locale designations for locales that support the Euro currency. For  “`en_US_POSIX`” the variant is “`POSIX`”, and for “`hy_AM_REVISED`” it is “`REVISED`”.

## See Also

### Constants

- [`identifier`](identifier.md) — Specifies locale identifier.
- [`languageCode`](languagecode.md) — Specifies the locale language code.
- [`countryCode`](countrycode.md) — Specifies the locale country code.
- [`scriptCode`](scriptcode.md) — Specifies the locale script code.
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
- [`collatorIdentifier`](collatoridentifier.md) — Specifies the collation identifier for the locale.
