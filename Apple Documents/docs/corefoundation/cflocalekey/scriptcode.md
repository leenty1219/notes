---
title: "scriptCode"
path: /documentation/corefoundation/cflocalekey/scriptcode
url: https://developer.apple.com/documentation/corefoundation/cflocalekey/scriptcode
kind: property
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# scriptCode

*Type Property*

Specifies the locale script code.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
static let scriptCode: CFLocaleKey!
```

## Discussion

The corresponding value is a CFString containing a Unicode script tag (strictly, an ISO 15924 script tag). Usually this is empty (it is for “`ja_JP`”). It may be present for locales where a script *must* be specified, for example “`uz-Latn-UZ`” vs. “`uz-Cyrl-UZ`” for Uzbek in Latin vs. Cyrillic (in the first case the script code is “`Latn`”, and in the second it is “`Cyrl`”).

## See Also

### Constants

- [`identifier`](identifier.md) — Specifies locale identifier.
- [`languageCode`](languagecode.md) — Specifies the locale language code.
- [`countryCode`](countrycode.md) — Specifies the locale country code.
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
