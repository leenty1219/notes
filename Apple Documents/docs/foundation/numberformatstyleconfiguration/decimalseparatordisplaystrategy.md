---
title: "NumberFormatStyleConfiguration.DecimalSeparatorDisplayStrategy"
path: /documentation/foundation/numberformatstyleconfiguration/decimalseparatordisplaystrategy
url: https://developer.apple.com/documentation/foundation/numberformatstyleconfiguration/decimalseparatordisplaystrategy
kind: struct
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# NumberFormatStyleConfiguration.DecimalSeparatorDisplayStrategy

*Structure*

A structure that an integer format style uses to configure a decimal separator display strategy.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
struct DecimalSeparatorDisplayStrategy
```

## Topics

### Decimal separator display strategies

- [`always`](decimalseparatordisplaystrategy/always.md) — A strategy that always displays decimal separators.
- [`automatic`](decimalseparatordisplaystrategy/automatic.md) — A strategy to automatically configure locale-appropriate decimal separator display behavior.

## Relationships

### Conforms To

- [`CustomStringConvertible`](../../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Decodable`](../../swift/decodable.md) — A type that can decode itself from an external representation.
- [`Encodable`](../../swift/encodable.md) — A type that can encode itself to an external representation.
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Specifying Configuration

- [`NumberFormatStyleConfiguration.Grouping`](grouping.md) — A structure that an integer format style uses to configure grouping.
- [`NumberFormatStyleConfiguration.Precision`](precision.md) — A structure that an integer format style uses to configure precision.
- [`NumberFormatStyleConfiguration.RoundingRule`](roundingrule.md) — The type used for rounding rule values.
- [`NumberFormatStyleConfiguration.SignDisplayStrategy`](signdisplaystrategy.md) — A structure that an integer format style uses to configure a sign display strategy.
- [`NumberFormatStyleConfiguration.Notation`](notation.md) — A structure that an integer format style uses to configure notation.
