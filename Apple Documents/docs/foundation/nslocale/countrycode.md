---
title: "countryCode"
path: /documentation/foundation/nslocale/countrycode
url: https://developer.apple.com/documentation/foundation/nslocale/countrycode
kind: property
module: Foundation
platforms: "iOS 10.0+ (deprecated 27.2), iPadOS 10.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.12+ (deprecated 27.2), tvOS 10.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2), watchOS 3.0+ (deprecated 27.2)"
---

# countryCode

*Instance Property*

The country or region code for the locale.

**Availability:** iOS 10.0+ (deprecated 27.2), iPadOS 10.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.12+ (deprecated 27.2), tvOS 10.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2), watchOS 3.0+ (deprecated 27.2)

```swift
var countryCode: String? { get }
```

## Discussion

Examples of country or region codes include `"GB"`, `"FR"`, and `"HK"`.

Use [`localizedString(forCountryCode:)`](localizedstring(forcountrycode_)~d60e37.md) to obtain a version of the value suitable for display to the user.

This property contains the same value returned by the [`object(forKey:)`](object(forkey_)~d522e8.md) method when passing the [`countryCode`](key/countrycode.md) key.

## See Also

### Related Documentation

- [`isoCountryCodes`](isocountrycodes.md) — The list of known country or region codes.

### Getting Information About a Locale

- [`localeIdentifier`](localeidentifier.md) — The identifier for the locale.
- [`languageCode`](languagecode.md) — The language code for the locale.
- [`scriptCode`](scriptcode.md) — The script code for the locale.
- [`variantCode`](variantcode.md) — The variant code for the locale.
- [`exemplarCharacterSet`](exemplarcharacterset.md) — The exemplar character set for the locale.
- [`collationIdentifier`](collationidentifier.md) — The collation identifier for the locale.
- [`collatorIdentifier`](collatoridentifier.md) — The collator identifier for the locale.
- [`usesMetricSystem`](usesmetricsystem.md) — A Boolean value that indicates whether the locale uses the metric system.
- [`decimalSeparator`](decimalseparator.md) — The decimal separator for the locale.
- [`groupingSeparator`](groupingseparator.md) — The grouping separator for the locale.
- [`currencyCode`](currencycode.md) — The currency code for the locale.
- [`currencySymbol`](currencysymbol.md) — The currency symbol for the locale.
- [`calendarIdentifier`](calendaridentifier.md) — The calendar identifier for the locale.
- [`quotationBeginDelimiter`](quotationbegindelimiter.md) — The begin quotation symbol for the locale.
- [`quotationEndDelimiter`](quotationenddelimiter.md) — The end quotation symbol for the locale.
