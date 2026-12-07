---
title: "CurrencyFormatStyleConfiguration.Presentation"
path: /documentation/foundation/currencyformatstyleconfiguration/presentation
url: https://developer.apple.com/documentation/foundation/currencyformatstyleconfiguration/presentation
kind: struct
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# CurrencyFormatStyleConfiguration.Presentation

*Structure*

A structure used to configure the presentation of currency format styles.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
struct Presentation
```

## Topics

### Specifying presentation

- [`fullName`](presentation/fullname.md) — A presentation that shows the full name of the currency.
- [`isoCode`](presentation/isocode.md) — A presentation that shows the ISO code of the currency.
- [`narrow`](presentation/narrow.md) — A presentation that shows a condensed expression of the currency.
- [`standard`](presentation/standard.md) — A presentation that shows a standard expression of the currency.

## Relationships

### Conforms To

- [`Decodable`](../../swift/decodable.md) — A type that can decode itself from an external representation.
- [`Encodable`](../../swift/encodable.md) — A type that can encode itself to an external representation.
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Specifying Configuration

- [`CurrencyFormatStyleConfiguration.Grouping`](grouping.md) — The type used to configure grouping for currency format styles.
- [`CurrencyFormatStyleConfiguration.Precision`](precision.md) — The type used to configure precision for currency format styles.
- [`CurrencyFormatStyleConfiguration.DecimalSeparatorDisplayStrategy`](decimalseparatordisplaystrategy.md) — The type used to configure decimal separator display strategies for currency format styles.
- [`CurrencyFormatStyleConfiguration.RoundingRule`](roundingrule.md) — The type used to configure rounding rules for currency format styles.
- [`CurrencyFormatStyleConfiguration.SignDisplayStrategy`](signdisplaystrategy.md) — A structure used to configure sign display strategies for currency format styles.
