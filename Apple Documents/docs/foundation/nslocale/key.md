---
title: "NSLocale.Key"
path: /documentation/foundation/nslocale/key
url: https://developer.apple.com/documentation/foundation/nslocale/key
kind: struct
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSLocale.Key

*Structure*

The keys used to access components of a locale.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
struct Key
```

## Discussion

Use these keys with the methods [`object(forKey:)`](object(forkey_)~d522e8.md) and [`displayName(forKey:value:)`](displayname(forkey_value_)~d8c370.md).

## Topics

### Initializers

- [`init(rawValue:)`](key/init(rawvalue_)~856649.md)

### Keys

- [`identifier`](key/identifier.md) — The locale identifier.
- [`countryCode`](key/countrycode.md) — The locale country or region code.
- [`languageCode`](key/languagecode.md) — The locale language code.
- [`scriptCode`](key/scriptcode.md) — The locale script code.
- [`variantCode`](key/variantcode.md) — The locale variant code.
- [`exemplarCharacterSet`](key/exemplarcharacterset.md) — The exemplar character set for the locale.
- [`calendar`](key/calendar.md) — The calendar associated with the locale.
- [`collationIdentifier`](key/collationidentifier.md) — The collation associated with the locale.
- [`collatorIdentifier`](key/collatoridentifier.md) — The collation identifier for the locale.
- [`usesMetricSystem`](key/usesmetricsystem.md) — A flag that indicates whether the locale uses the metric system.
- [`measurementSystem`](key/measurementsystem.md) — The measurement system associated with the locale.
- [`decimalSeparator`](key/decimalseparator.md) — The decimal separator associated with the locale.
- [`groupingSeparator`](key/groupingseparator.md) — The numeric grouping separator associated with the locale.
- [`currencySymbol`](key/currencysymbol.md) — The currency symbol associated with the locale.
- [`currencyCode`](key/currencycode.md) — The currency code associated with the locale.
- [`quotationEndDelimiterKey`](key/quotationenddelimiterkey.md) — The end quotation symbol associated with the locale.
- [`quotationBeginDelimiterKey`](key/quotationbegindelimiterkey.md) — The begin quotation symbol associated with the locale.
- [`alternateQuotationEndDelimiterKey`](key/alternatequotationenddelimiterkey.md) — The alternate end quotation symbol associated with the locale.
- [`alternateQuotationBeginDelimiterKey`](key/alternatequotationbegindelimiterkey.md) — The alternating begin quotation symbol associated with the locale.

## Relationships

### Conforms To

- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Accessing Locale Information by Key

- [`object(forKey:)`](object(forkey_)~d522e8.md) — Returns the value of the component corresponding to the specified key.
- [`displayName(forKey:value:)`](displayname(forkey_value_)~d8c370.md) — Returns the display name for the given locale component value.
