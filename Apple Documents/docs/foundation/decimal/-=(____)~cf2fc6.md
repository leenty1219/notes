---
title: "-=(_:_:)"
path: /documentation/foundation/decimal/-=(_:_:)
url: https://developer.apple.com/documentation/foundation/decimal/-=(_:_:)
kind: op
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# -=(_:_:)

*Operator*

Subtracts one decimal number from another, storing the result in the first number.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
static func -= (lhs: inout Decimal, rhs: Decimal)
```

## Parameters

- `lhs`: The value to subtract from.
- `rhs`: The value to subtract.

## Discussion

If the result of this operation requires more precision than the `Decimal` type can provide, the result is rounded using the [`NSDecimalNumber.RoundingMode.plain`](../nsdecimalnumber/roundingmode/plain.md) rounding mode. To specify a different rounding mode, use the [`NSDecimalSubtract(_:_:_:_:)`](../nsdecimalsubtract(________)~e7d7a4.md) function instead.
