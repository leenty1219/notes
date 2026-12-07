---
title: "NSDecimalNumber.CalculationError"
path: /documentation/foundation/nsdecimalnumber/calculationerror
url: https://developer.apple.com/documentation/foundation/nsdecimalnumber/calculationerror
kind: enum
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSDecimalNumber.CalculationError

*Enumeration*

Calculation error constants used to describe an error in [`exceptionDuringOperation(_:error:leftOperand:rightOperand:)`](../nsdecimalnumberbehaviors/exceptionduringoperation(__error_leftoperand_rightoperand_)~33e8fc.md).

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
enum CalculationError
```

## Topics

### Constants

- [`NSDecimalNumber.CalculationError.noError`](calculationerror/noerror.md) — No error occurred.
- [`NSDecimalNumber.CalculationError.lossOfPrecision`](calculationerror/lossofprecision.md) — The number can’t be represented in 38 significant digits.
- [`NSDecimalNumber.CalculationError.overflow`](calculationerror/overflow.md) — The number is too large to represent.
- [`NSDecimalNumber.CalculationError.underflow`](calculationerror/underflow.md) — The number is too small to represent.
- [`NSDecimalNumber.CalculationError.divideByZero`](calculationerror/dividebyzero.md) — The caller tried to divide by `0`.

### Initializers

- [`init(rawValue:)`](calculationerror/init(rawvalue_)~856649.md)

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
- [`NSDecimalNumber.RoundingMode`](roundingmode.md) — These constants specify rounding behaviors.
- [`Decimal.CalculationError`](../decimal/calculationerror.md) — An alias for a type that specifies possible calculation errors.
