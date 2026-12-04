---
title: "adding(_:)"
path: /documentation/foundation/nsdecimalnumber/adding(_:)
url: https://developer.apple.com/documentation/foundation/nsdecimalnumber/adding(_:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# adding(_:)

*Instance Method*

Adds this number to another given number.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func adding(_ decimalNumber: NSDecimalNumber) -> NSDecimalNumber
```

## Parameters

- `decimalNumber`: The number to add to the receiver.

## Return Value

A new `NSDecimalNumber` object whose value is the sum of the receiver and `decimalNumber`.

## Discussion

This method uses the default behavior when handling calculation errors and rounding.

## See Also

### Related Documentation

- [`defaultBehavior`](defaultbehavior.md) — The way arithmetic methods round off and handle error conditions.

### Performing Arithmetic

- [`subtracting(_:)`](subtracting(__)~16d7a3.md) — Subtracts another given number from this one.
- [`multiplying(by:)`](multiplying(by_)~46d248.md) — Multiplies the number by another given number.
- [`dividing(by:)`](dividing(by_)~bca52c.md) — Divides the number by another given number.
- [`raising(toPower:)`](raising(topower_)~1a8ddc.md) — Raises the number to a given power.
- [`multiplying(byPowerOf10:)`](multiplying(bypowerof10_)~400925.md) — Multiplies the number by 10 raised to the given power.
- [`adding(_:withBehavior:)`](adding(__withbehavior_)~ae320b.md) — Adds this number to another given number using the specified behavior.
- [`subtracting(_:withBehavior:)`](subtracting(__withbehavior_)~5c5f38.md) — Subtracts this a given number from this one using the specified behavior.
- [`multiplying(by:withBehavior:)`](multiplying(by_withbehavior_)~fbb1e6.md) — Multiplies this number by another given number using the specified behavior.
- [`dividing(by:withBehavior:)`](dividing(by_withbehavior_)~c57e6a.md) — Divides this number by another given number using the specified behavior.
- [`raising(toPower:withBehavior:)`](raising(topower_withbehavior_)~7bcf88.md) — Raises the number to a given power using the specified behavior.
- [`multiplying(byPowerOf10:withBehavior:)`](multiplying(bypowerof10_withbehavior_)~1c64a9.md) — Multiplies the number by 10 raised to the given power using the specified behavior.
