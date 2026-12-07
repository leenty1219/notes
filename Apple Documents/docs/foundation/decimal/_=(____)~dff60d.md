---
title: "/=(_:_:)"
path: /documentation/foundation/decimal/_=(_:_:)
url: https://developer.apple.com/documentation/foundation/decimal/_=(_:_:)
kind: op
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# /=(_:_:)

*Operator*

Divides one decimal number by another, storing the result in the first number.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
static func /= (lhs: inout Decimal, rhs: Decimal)
```

## Parameters

- `lhs`: The value to divide.
- `rhs`: The value to divide `lhs` by.

## Discussion

If the result of this operation requires more precision than the `Decimal` type can provide, the result is rounded using the [`NSDecimalNumber.RoundingMode.plain`](../nsdecimalnumber/roundingmode/plain.md) rounding mode. To specify a different rounding mode, use the [`NSDecimalDivide(_:_:_:_:)`](../nsdecimaldivide(________)~70ff96.md) function instead.
