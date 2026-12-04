---
title: "init(mantissa:exponent:isNegative:)"
path: /documentation/foundation/nsdecimalnumber/init(mantissa:exponent:isnegative:)
url: https://developer.apple.com/documentation/foundation/nsdecimalnumber/init(mantissa:exponent:isnegative:)
kind: init
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(mantissa:exponent:isNegative:)

*Initializer*

Initializes a decimal number using the given mantissa, exponent, and sign.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
convenience init(mantissa: UInt64, exponent: Int16, isNegative flag: Bool)
```

## Parameters

- `mantissa`: The mantissa for the new decimal number object.
- `exponent`: The exponent for the new decimal number object.
- `flag`: A Boolean value that specifies whether the sign of the number is negative.

## Return Value

An `NSDecimalNumber` object initialized using the given mantissa, exponent, and sign.

## Discussion

The arguments express a number in a type of scientific notation that requires the mantissa to be an integer. So, for example, if the number to be represented is 1.23, it is expressed as 123x10^–2—`mantissa` is 123; `exponent` is –2; and `isNegative`, which refers to the sign of the mantissa, is [`false`](../../swift/false.md).

## See Also

### Initializing a Decimal Number

- [`init(decimal:)`](init(decimal_)~6fc15f.md) — Initializes a decimal number to represent a given decimal.
- [`init(string:)`](init(string_)~61b880.md) — Initializes a decimal number so that its value is equivalent to that in a given numeric string.
- [`init(string:locale:)`](init(string_locale_)~e7e6c6.md) — Initializes a decimal number so that its value is equivalent to that in a given numeric string, interpreted using a given locale.
