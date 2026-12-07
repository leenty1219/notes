---
title: "collationIdentifier"
path: /documentation/foundation/locale/collationidentifier
url: https://developer.apple.com/documentation/foundation/locale/collationidentifier
kind: property
module: Foundation
platforms: "iOS 8.0+ (deprecated 16.0), iPadOS 8.0+ (deprecated 16.0), Mac Catalyst 8.0+ (deprecated 16.0), macOS 10.10+ (deprecated 13.0), tvOS 9.0+ (deprecated 16.0), visionOS 1.0+, watchOS 2.0+ (deprecated 9.0)"
---

# collationIdentifier

*Instance Property*

The collation identifier for the locale, or `nil` if it has none.

**Availability:** iOS 8.0+ (deprecated 16.0), iPadOS 8.0+ (deprecated 16.0), Mac Catalyst 8.0+ (deprecated 16.0), macOS 10.10+ (deprecated 13.0), tvOS 9.0+ (deprecated 16.0), visionOS 1.0+, watchOS 2.0+ (deprecated 9.0)

```swift
var collationIdentifier: String? { get }
```

## Discussion

For example, for the locale “en_US@collation=phonebook”, returns “phonebook”.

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
- [`collatorIdentifier`](collatoridentifier.md) — The collator identifier of the locale.
- [`usesMetricSystem`](usesmetricsystem.md) — A Boolean that is true if the locale uses the metric system. *(deprecated)*
- [`decimalSeparator`](decimalseparator.md) — The decimal separator of the locale.
- [`groupingSeparator`](groupingseparator.md) — The grouping separator of the locale.
- [`currencyCode`](currencycode.md) — The currency code of the locale.
- [`currencySymbol`](currencysymbol.md) — The currency symbol of the locale.
