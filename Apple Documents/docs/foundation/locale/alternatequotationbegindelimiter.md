---
title: "alternateQuotationBeginDelimiter"
path: /documentation/foundation/locale/alternatequotationbegindelimiter
url: https://developer.apple.com/documentation/foundation/locale/alternatequotationbegindelimiter
kind: property
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# alternateQuotationBeginDelimiter

*Instance Property*

The alternate quotation begin delimiter of the locale.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var alternateQuotationBeginDelimiter: String? { get }
```

## Discussion

For example, returns `‘` for “en_US”, and `『` for “zh-Hant-HK”.

## See Also

### Getting information about a locale

- [`identifier`](identifier.md) — The identifier of the locale.
- [`identifier(_:)`](identifier(__)~8a8cdd.md) — Returns the locale identifier, in the specified standard format.
- [`Locale.IdentifierType`](identifiertype.md) — A type that indicates the standard that defines a locale’s identifier.
- [`calendar`](calendar.md) — The calendar for the locale, or the Gregorian calendar as a fallback.
- [`regionCode`](regioncode.md) — The region code of the locale, or `nil` if it has none.
- [`languageCode`](languagecode-swift.property.md) — The language code of the locale, or `nil` if has none.
- [`scriptCode`](scriptcode.md) — The script code of the locale, or `nil` if has none.
- [`variantCode`](variantcode.md) — The variant code for the locale, or `nil` if it has none.
- [`exemplarCharacterSet`](exemplarcharacterset.md) — The exemplar character set for the locale, or `nil` if has none.
- [`collationIdentifier`](collationidentifier.md) — The collation identifier for the locale, or `nil` if it has none.
- [`collatorIdentifier`](collatoridentifier.md) — The collator identifier of the locale.
- [`usesMetricSystem`](usesmetricsystem.md) — A Boolean that is true if the locale uses the metric system. *(deprecated)*
- [`decimalSeparator`](decimalseparator.md) — The decimal separator of the locale.
- [`groupingSeparator`](groupingseparator.md) — The grouping separator of the locale.
- [`currencyCode`](currencycode.md) — The currency code of the locale.
