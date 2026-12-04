---
title: "NSDecimalCopy(_:_:)"
path: /documentation/foundation/nsdecimalcopy(_:_:)
url: https://developer.apple.com/documentation/foundation/nsdecimalcopy(_:_:)
kind: func
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSDecimalCopy(_:_:)

*Function*

Copies the value of a decimal number.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func NSDecimalCopy(_ destination: UnsafeMutablePointer<Decimal>, _ source: UnsafePointer<Decimal>)
```

## Parameters

- `destination`: A [`Decimal`](decimal.md) reference that receives the copied value.
- `source`: A source [`Decimal`](decimal.md) to copy.

## Discussion

Copies the value in `source` to `destination`.

For more information, see [Number and Value Programming Topics](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/NumbersandValues/NumbersandValues.html#//apple_ref/doc/uid/10000038i).

## See Also

### Creating a decimal from another decimal

- [`init(signOf:magnitudeOf:)`](decimal/init(signof_magnitudeof_)~1a0147.md) — Creates and initializes a decimal with the sign and magnitude of the given decimals.
