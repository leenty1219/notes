---
title: "raising(toPower:)"
path: /documentation/foundation/nsdecimalnumber/raising(topower:)
url: https://developer.apple.com/documentation/foundation/nsdecimalnumber/raising(topower:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# raising(toPower:)

*Instance Method*

Raises the number to a given power.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func raising(toPower power: Int) -> NSDecimalNumber
```

## Parameters

- `power`: The power to which to raise the receiver.

## Return Value

A new `NSDecimalNumber` object whose value is the value of the receiver raised to the power `power`.

## Discussion

This method uses the default behavior when handling calculation errors and when rounding.

## See Also

### Related Documentation

- [`defaultBehavior`](defaultbehavior.md) — The way arithmetic methods round off and handle error conditions.

### Performing Arithmetic

- [`adding(_:)`](adding(__)~2866f2.md) — Adds this number to another given number.
- [`subtracting(_:)`](subtracting(__)~16d7a3.md) — Subtracts another given number from this one.
- [`multiplying(by:)`](multiplying(by_)~46d248.md) — Multiplies the number by another given number.
- [`dividing(by:)`](dividing(by_)~bca52c.md) — Divides the number by another given number.
- [`multiplying(byPowerOf10:)`](multiplying(bypowerof10_)~400925.md) — Multiplies the number by 10 raised to the given power.
- [`adding(_:withBehavior:)`](adding(__withbehavior_)~ae320b.md) — Adds this number to another given number using the specified behavior.
- [`subtracting(_:withBehavior:)`](subtracting(__withbehavior_)~5c5f38.md) — Subtracts this a given number from this one using the specified behavior.
- [`multiplying(by:withBehavior:)`](multiplying(by_withbehavior_)~fbb1e6.md) — Multiplies this number by another given number using the specified behavior.
- [`dividing(by:withBehavior:)`](dividing(by_withbehavior_)~c57e6a.md) — Divides this number by another given number using the specified behavior.
- [`raising(toPower:withBehavior:)`](raising(topower_withbehavior_)~7bcf88.md) — Raises the number to a given power using the specified behavior.
- [`multiplying(byPowerOf10:withBehavior:)`](multiplying(bypowerof10_withbehavior_)~1c64a9.md) — Multiplies the number by 10 raised to the given power using the specified behavior.
