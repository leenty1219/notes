---
title: "NumberFormatStyleConfiguration.Grouping"
path: /documentation/foundation/numberformatstyleconfiguration/grouping
url: https://developer.apple.com/documentation/foundation/numberformatstyleconfiguration/grouping
kind: struct
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# NumberFormatStyleConfiguration.Grouping

*Structure*

A structure that an integer format style uses to configure grouping.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
struct Grouping
```

## Topics

### Grouping configurations

- [`automatic`](grouping/automatic.md) — A grouping behvaior that automatically applies locale-appropriate grouping.
- [`never`](grouping/never.md) — A grouping behvaior that never groups digits.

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
- [`NumberFormatStyleConfiguration.Precision`](precision.md) — A structure that an integer format style uses to configure precision.
- [`NumberFormatStyleConfiguration.RoundingRule`](roundingrule.md) — The type used for rounding rule values.
- [`NumberFormatStyleConfiguration.SignDisplayStrategy`](signdisplaystrategy.md) — A structure that an integer format style uses to configure a sign display strategy.
- [`NumberFormatStyleConfiguration.Notation`](notation.md) — A structure that an integer format style uses to configure notation.
