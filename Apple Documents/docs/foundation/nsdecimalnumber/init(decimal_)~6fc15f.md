---
title: "init(decimal:)"
path: /documentation/foundation/nsdecimalnumber/init(decimal:)
url: https://developer.apple.com/documentation/foundation/nsdecimalnumber/init(decimal:)
kind: init
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(decimal:)

*Initializer*

Initializes a decimal number to represent a given decimal.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
init(decimal dcm: Decimal)
```

## Parameters

- `dcm`: The value of the new object.

## Return Value

An `NSDecimalNumber` object initialized to represent `dcm`.

## Discussion

This method is the designated initializer for `NSDecimalNumber`.

## See Also

### Initializing a Decimal Number

- [`init(mantissa:exponent:isNegative:)`](init(mantissa_exponent_isnegative_)~63a516.md) — Initializes a decimal number using the given mantissa, exponent, and sign.
- [`init(string:)`](init(string_)~61b880.md) — Initializes a decimal number so that its value is equivalent to that in a given numeric string.
- [`init(string:locale:)`](init(string_locale_)~e7e6c6.md) — Initializes a decimal number so that its value is equivalent to that in a given numeric string, interpreted using a given locale.
