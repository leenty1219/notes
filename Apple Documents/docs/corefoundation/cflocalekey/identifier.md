---
title: "identifier"
path: /documentation/corefoundation/cflocalekey/identifier
url: https://developer.apple.com/documentation/corefoundation/cflocalekey/identifier
kind: property
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# identifier

*Type Property*

Specifies locale identifier.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
static let identifier: CFLocaleKey!
```

## Discussion

The corresponding value is a CFString containing the POSIX locale identifier as used by ICU, such as “`ja_JP`”. If you have a variant locale or a different currency or calendar, it can be as complex as “`en_US_POSIX@calendar=japanese;currency=EUR`” or “`az_Cyrl_AZ@calendar=buddhist;currency=JPY`”.

## See Also

### Constants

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
- [`collatorIdentifier`](collatoridentifier.md) — Specifies the collation identifier for the locale.
