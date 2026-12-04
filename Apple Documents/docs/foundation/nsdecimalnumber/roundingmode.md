---
title: "NSDecimalNumber.RoundingMode"
path: /documentation/foundation/nsdecimalnumber/roundingmode
url: https://developer.apple.com/documentation/foundation/nsdecimalnumber/roundingmode
kind: enum
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSDecimalNumber.RoundingMode

*Enumeration*

These constants specify rounding behaviors.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
enum RoundingMode
```

## Overview

The rounding mode matters only if the [`scale()`](../nsdecimalnumberbehaviors/scale().md) method sets a limit on the precision of `NSDecimalNumber` return values. It has no effect if [`scale()`](../nsdecimalnumberbehaviors/scale().md) returns `NSDecimalNoScale`. Assuming that [`scale()`](../nsdecimalnumberbehaviors/scale().md) returns 1, the rounding mode has the following effects on various original values:

| Original Value | NSRoundPlain | NSRoundDown & NS RoundUp | NSRoundBankers |
|---|---|---|---|
| 1.24 | 1.2 | 1.2 & 1.3 | 1.2 |
| 1.26 | 1.3 | 1.2 & 1.3 | 1.3 |
| 1.25 | 1.3 | 1.2 & 1.3 | 1.2 |
| 1.35 | 1.4 | 1.3  & 1.4 | 1.4 |
| –1.35 | –1.4 | –1.4  & -1.3 | –1.4 |

## Topics

### Constants

- [`NSDecimalNumber.RoundingMode.plain`](roundingmode/plain.md) — Round to the closest possible return value; when caught halfway between two positive numbers, round up; when caught between two negative numbers, round down.
- [`NSDecimalNumber.RoundingMode.down`](roundingmode/down.md) — Round return values down.
- [`NSDecimalNumber.RoundingMode.up`](roundingmode/up.md) — Round return values up.
- [`NSDecimalNumber.RoundingMode.bankers`](roundingmode/bankers.md) — Round to the closest possible return value; when halfway between two possibilities, return the possibility whose last digit is even.

### Initializers

- [`init(rawValue:)`](roundingmode/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Performing arithmetic using references

- [`NSDecimalCompact(_:)`](../nsdecimalcompact(__)~4e87ba.md) — Compacts the decimal structure for efficiency.
- [`NSDecimalAdd(_:_:_:_:)`](../nsdecimaladd(________)~c5c6c5.md) — Adds two decimal values.
- [`NSDecimalSubtract(_:_:_:_:)`](../nsdecimalsubtract(________)~e7d7a4.md) — Subtracts one decimal value from another.
- [`NSDecimalDivide(_:_:_:_:)`](../nsdecimaldivide(________)~70ff96.md) — Divides one decimal value by another.
- [`NSDecimalMultiply(_:_:_:_:)`](../nsdecimalmultiply(________)~06c9c2.md) — Multiplies two decimal numbers together.
- [`NSDecimalMultiplyByPowerOf10(_:_:_:_:)`](../nsdecimalmultiplybypowerof10(________)~9b9db3.md) — Multiplies a decimal by the specified power of 10.
- [`NSDecimalRound(_:_:_:_:)`](../nsdecimalround(________)~4aa957.md) — Rounds off the decimal value.
- [`NSDecimalPower(_:_:_:_:)`](../nsdecimalpower(________)~7bb196.md) — Raises the decimal value to the specified power.
- [`NSDecimalNormalize(_:_:_:)`](../nsdecimalnormalize(______)~c3575b.md) — Normalizes the internal format of two decimal numbers to simplify later operations.
- [`Decimal.RoundingMode`](../decimal/roundingmode.md) — An alias for an enumeration that specifies possible rounding modes.
- [`Decimal.CalculationError`](../decimal/calculationerror.md) — An alias for a type that specifies possible calculation errors.
- [`NSDecimalNumber.CalculationError`](calculationerror.md) — Calculation error constants used to describe an error in [`exceptionDuringOperation(_:error:leftOperand:rightOperand:)`](../nsdecimalnumberbehaviors/exceptionduringoperation(__error_leftoperand_rightoperand_)~33e8fc.md).
