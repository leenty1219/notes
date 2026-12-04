---
title: "NumberFormatStyleConfiguration.Precision"
path: /documentation/foundation/numberformatstyleconfiguration/precision
url: https://developer.apple.com/documentation/foundation/numberformatstyleconfiguration/precision
kind: struct
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# NumberFormatStyleConfiguration.Precision

*Structure*

A structure that an integer format style uses to configure precision.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
struct Precision
```

## Topics

### Precision configurations

- [`significantDigits(_:)`](precision/significantdigits(__)-2rp7g~4cdc58.md) — Returns a precision that constrains formatted values to a range of significant digits.
- [`significantDigits(_:)`](precision/significantdigits(__)-9dvpr~678509.md) — Returns a precision that constrains formatted values to a given number of significant digits.
- [`integerAndFractionLength(integerLimits:fractionLimits:)`](precision/integerandfractionlength(integerlimits_fractionlimits_)~18226c.md) — Returns a precision that constrains formatted values to ranges of allowed digits in the integer and fraction parts.
- [`integerAndFractionLength(integer:fraction:)`](precision/integerandfractionlength(integer_fraction_)~15f477.md) — Returns a precision that constrains formatted values a given number of allowed digits in the integer and fraction parts.
- [`integerLength(_:)`](precision/integerlength(__)-u8ua~077cac.md) — Returns a precision that constrains formatted values to a range of allowed digits in the integer part.
- [`integerLength(_:)`](precision/integerlength(__)-1njyz~48e7e9.md) — Returns a precision that constrains formatted values to a given number of allowed digits in the integer part.
- [`fractionLength(_:)`](precision/fractionlength(__)-w6fk~696ce2.md) — Returns a precision that constrains formatted values to a range of allowed digits in the fraction part.
- [`fractionLength(_:)`](precision/fractionlength(__)-3wkd9~d9809a.md) — Returns a precision that constrains formatted values to a given number of allowed digits in the fraction part.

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

- [`NumberFormatStyleConfiguration.DecimalSeparatorDisplayStrategy`](decimalseparatordisplaystrategy.md) — A structure that an integer format style uses to configure a decimal separator display strategy.
- [`NumberFormatStyleConfiguration.Grouping`](grouping.md) — A structure that an integer format style uses to configure grouping.
- [`NumberFormatStyleConfiguration.RoundingRule`](roundingrule.md) — The type used for rounding rule values.
- [`NumberFormatStyleConfiguration.SignDisplayStrategy`](signdisplaystrategy.md) — A structure that an integer format style uses to configure a sign display strategy.
- [`NumberFormatStyleConfiguration.Notation`](notation.md) — A structure that an integer format style uses to configure notation.
