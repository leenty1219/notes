---
title: "init(signOf:magnitudeOf:)"
path: /documentation/foundation/decimal/init(signof:magnitudeof:)
url: https://developer.apple.com/documentation/foundation/decimal/init(signof:magnitudeof:)
kind: init
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(signOf:magnitudeOf:)

*Initializer*

Creates and initializes a decimal with the sign and magnitude of the given decimals.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
init(signOf: Decimal, magnitudeOf magnitude: Decimal)
```

## Parameters

- `signOf`: A [`Decimal`](../decimal.md) to use for the sign of the newly-created [`Decimal`](../decimal.md).
- `magnitude`: A [`Decimal`](../decimal.md) to use for the magnitude of the newly-created [`Decimal`](../decimal.md).

## See Also

### Creating a decimal from another decimal

- [`NSDecimalCopy(_:_:)`](../nsdecimalcopy(____)~d64afd.md) — Copies the value of a decimal number.
