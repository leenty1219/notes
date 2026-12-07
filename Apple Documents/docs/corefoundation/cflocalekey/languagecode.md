---
title: "languageCode"
path: /documentation/corefoundation/cflocalekey/languagecode
url: https://developer.apple.com/documentation/corefoundation/cflocalekey/languagecode
kind: property
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# languageCode

*Type Property*

Specifies the locale language code.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
static let languageCode: CFLocaleKey!
```

## Discussion

The corresponding value is a CFString containing an ISO 639-x/IETF BCP 47 language identifier, such as “`ja`”.

## See Also

### Constants

- [`identifier`](identifier.md) — Specifies locale identifier.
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
- [`collatorIdentifier`](collatoridentifier.md) — Specifies the collation identifier for the locale.
