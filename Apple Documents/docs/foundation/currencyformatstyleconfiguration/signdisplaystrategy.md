---
title: "CurrencyFormatStyleConfiguration.SignDisplayStrategy"
path: /documentation/foundation/currencyformatstyleconfiguration/signdisplaystrategy
url: https://developer.apple.com/documentation/foundation/currencyformatstyleconfiguration/signdisplaystrategy
kind: struct
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# CurrencyFormatStyleConfiguration.SignDisplayStrategy

*Structure*

A structure used to configure sign display strategies for currency format styles.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
struct SignDisplayStrategy
```

## Topics

### Specifying sign display strategy

- [`never`](signdisplaystrategy/never.md) — A strategy to never show the sign.
- [`automatic`](signdisplaystrategy/automatic.md) — A strategy to automatically configure sign display.
- [`accounting`](signdisplaystrategy/accounting.md) — A sign display strategy to use accounting principles.
- [`accountingAlways(showZero:)`](signdisplaystrategy/accountingalways(showzero_)~3d709f.md) — A sign display strategy to use accounting principles, with a configurable behavior for handling zero values.
- [`always(showZero:)`](signdisplaystrategy/always(showzero_)~fd91cd.md) — A sign display strategy to always show the sign, with a configurable behavior for handling zero values.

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
- [`CurrencyFormatStyleConfiguration.Presentation`](presentation.md) — A structure used to configure the presentation of currency format styles.
