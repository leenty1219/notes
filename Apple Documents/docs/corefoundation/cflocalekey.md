---
title: "CFLocaleKey"
path: /documentation/corefoundation/cflocalekey
url: https://developer.apple.com/documentation/corefoundation/cflocalekey
kind: struct
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFLocaleKey

*Structure*

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
struct CFLocaleKey
```

## Topics

### Type Properties

- [`alternateQuotationBeginDelimiterKey`](cflocalekey/alternatequotationbegindelimiterkey.md) — Specifies the alternating begin quotation symbol associated with the locale. In some locales, when quotations are nested, the quotation characters alternate. Thus, `NSLocaleQuotationBeginDelimiterKey`, then `NSLocaleAlternateQuotationBeg...
- [`alternateQuotationEndDelimiterKey`](cflocalekey/alternatequotationenddelimiterkey.md) — Specifies the alternating end quotation symbol associated with the locale. In some locales, when quotations are nested, the quotation characters alternate. Thus, `NSLocaleQuotationEndDelimiterKey`, then `NSLocaleAlternateQuotationEndDeli...
- [`calendar`](cflocalekey/calendar.md) — Specifies the locale calendar.
- [`calendarIdentifier`](cflocalekey/calendaridentifier.md) — Specifies the locale calendar identifier.
- [`collationIdentifier`](cflocalekey/collationidentifier.md) — Specifies the locale collation identifier.
- [`collatorIdentifier`](cflocalekey/collatoridentifier.md) — Specifies the collation identifier for the locale.
- [`countryCode`](cflocalekey/countrycode.md) — Specifies the locale country code.
- [`currencyCode`](cflocalekey/currencycode.md) — Specifies the locale currency code.
- [`currencySymbol`](cflocalekey/currencysymbol.md) — Specifies the currency symbol.
- [`decimalSeparator`](cflocalekey/decimalseparator.md) — Specifies the decimal point string.
- [`exemplarCharacterSet`](cflocalekey/exemplarcharacterset.md) — Specifies the locale character set.
- [`groupingSeparator`](cflocalekey/groupingseparator.md) — Specifies the separator string between groups of digits.
- [`identifier`](cflocalekey/identifier.md) — Specifies locale identifier.
- [`languageCode`](cflocalekey/languagecode.md) — Specifies the locale language code.
- [`measurementSystem`](cflocalekey/measurementsystem.md) — Specifies the measurement system used.
- [`quotationBeginDelimiterKey`](cflocalekey/quotationbegindelimiterkey.md) — Specifies the begin quotation symbol associated with the locale.
- [`quotationEndDelimiterKey`](cflocalekey/quotationenddelimiterkey.md) — Specifies the end quotation symbol associated with the locale.
- [`scriptCode`](cflocalekey/scriptcode.md) — Specifies the locale script code.
- [`usesMetricSystem`](cflocalekey/usesmetricsystem.md) — Specifies the whether the locale uses the metric system.
- [`variantCode`](cflocalekey/variantcode.md) — Specifies the locale variant code.

### Initializers

- [`init(rawValue:)`](cflocalekey/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Data Types

- [`CFAllocatorTypeID`](cfallocatortypeid.md)
- [`CFCalendarIdentifier`](cfcalendaridentifier.md)
- [`CFDateFormatterKey`](cfdateformatterkey.md)
- [`CFErrorDomain`](cferrordomain.md)
- [`CFLocaleIdentifier`](cflocaleidentifier.md)
- [`CFNotificationName`](cfnotificationname.md)
- [`CFNumberFormatterKey`](cfnumberformatterkey.md)
- [`CFRunLoopMode`](cfrunloopmode.md)
- [`CFStreamPropertyKey`](cfstreampropertykey.md)
- [`CFTypeRef`](cftyperef.md) — An untyped “generic” reference to any Core Foundation object.
