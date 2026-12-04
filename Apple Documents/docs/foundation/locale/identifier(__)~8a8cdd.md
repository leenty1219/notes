---
title: "identifier(_:)"
path: /documentation/foundation/locale/identifier(_:)
url: https://developer.apple.com/documentation/foundation/locale/identifier(_:)
kind: method
module: Foundation
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# identifier(_:)

*Instance Method*

Returns the locale identifier, in the specified standard format.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
func identifier(_ type: Locale.IdentifierType) -> String
```

## Parameters

- `type`: The standard locale identifier format to use for the returned string.

## Return Value

The locale identifier, formatted in accordance with the specified identifier type.

## See Also

### Getting information about a locale

- [`identifier`](identifier.md) — The identifier of the locale.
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
- [`currencySymbol`](currencysymbol.md) — The currency symbol of the locale.
