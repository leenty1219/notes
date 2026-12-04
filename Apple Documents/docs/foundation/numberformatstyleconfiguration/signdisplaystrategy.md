---
title: "NumberFormatStyleConfiguration.SignDisplayStrategy"
path: /documentation/foundation/numberformatstyleconfiguration/signdisplaystrategy
url: https://developer.apple.com/documentation/foundation/numberformatstyleconfiguration/signdisplaystrategy
kind: struct
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# NumberFormatStyleConfiguration.SignDisplayStrategy

*Structure*

A structure that an integer format style uses to configure a sign display strategy.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
struct SignDisplayStrategy
```

## Topics

### Sign display strategies

- [`automatic`](signdisplaystrategy/automatic.md) — A strategy to automatically configure locale-appropriate sign display behavior.
- [`always(includingZero:)`](signdisplaystrategy/always(includingzero_)~5aa9fb.md) — A strategy to always display sign symbols.
- [`never`](signdisplaystrategy/never.md) — A strategy to never display sign symbols.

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

- [`NumberFormatStyleConfiguration.DecimalSeparatorDisplayStrategy`](decimalseparatordisplaystrategy.md) — A structure that an integer format style uses to configure a decimal separator display strategy.
- [`NumberFormatStyleConfiguration.Grouping`](grouping.md) — A structure that an integer format style uses to configure grouping.
- [`NumberFormatStyleConfiguration.Precision`](precision.md) — A structure that an integer format style uses to configure precision.
- [`NumberFormatStyleConfiguration.RoundingRule`](roundingrule.md) — The type used for rounding rule values.
- [`NumberFormatStyleConfiguration.Notation`](notation.md) — A structure that an integer format style uses to configure notation.
