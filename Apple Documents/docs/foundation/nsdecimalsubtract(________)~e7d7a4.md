---
title: "NSDecimalSubtract(_:_:_:_:)"
path: /documentation/foundation/nsdecimalsubtract(_:_:_:_:)
url: https://developer.apple.com/documentation/foundation/nsdecimalsubtract(_:_:_:_:)
kind: func
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSDecimalSubtract(_:_:_:_:)

*Function*

Subtracts one decimal value from another.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func NSDecimalSubtract(_ result: UnsafeMutablePointer<Decimal>, _ leftOperand: UnsafePointer<Decimal>, _ rightOperand: UnsafePointer<Decimal>, _ roundingMode: NSDecimalNumber.RoundingMode) -> NSDecimalNumber.CalculationError
```

## Discussion

Subtracts `rightOperand` from `leftOperand` and stores the difference, possibly rounded off according to `roundingMode`, in `result`.

For explanations of the possible return values and rounding modes, see [`NSDecimalAdd(_:_:_:_:)`](nsdecimaladd(________)~c5c6c5.md).

For more information, see [Number and Value Programming Topics](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/NumbersandValues/NumbersandValues.html#//apple_ref/doc/uid/10000038i).

## See Also

### Performing arithmetic using references

- [`NSDecimalCompact(_:)`](nsdecimalcompact(__)~4e87ba.md) — Compacts the decimal structure for efficiency.
- [`NSDecimalAdd(_:_:_:_:)`](nsdecimaladd(________)~c5c6c5.md) — Adds two decimal values.
- [`NSDecimalDivide(_:_:_:_:)`](nsdecimaldivide(________)~70ff96.md) — Divides one decimal value by another.
- [`NSDecimalMultiply(_:_:_:_:)`](nsdecimalmultiply(________)~06c9c2.md) — Multiplies two decimal numbers together.
- [`NSDecimalMultiplyByPowerOf10(_:_:_:_:)`](nsdecimalmultiplybypowerof10(________)~9b9db3.md) — Multiplies a decimal by the specified power of 10.
- [`NSDecimalRound(_:_:_:_:)`](nsdecimalround(________)~4aa957.md) — Rounds off the decimal value.
- [`NSDecimalPower(_:_:_:_:)`](nsdecimalpower(________)~7bb196.md) — Raises the decimal value to the specified power.
- [`NSDecimalNormalize(_:_:_:)`](nsdecimalnormalize(______)~c3575b.md) — Normalizes the internal format of two decimal numbers to simplify later operations.
- [`Decimal.RoundingMode`](decimal/roundingmode.md) — An alias for an enumeration that specifies possible rounding modes.
- [`NSDecimalNumber.RoundingMode`](nsdecimalnumber/roundingmode.md) — These constants specify rounding behaviors.
- [`Decimal.CalculationError`](decimal/calculationerror.md) — An alias for a type that specifies possible calculation errors.
- [`NSDecimalNumber.CalculationError`](nsdecimalnumber/calculationerror.md) — Calculation error constants used to describe an error in [`exceptionDuringOperation(_:error:leftOperand:rightOperand:)`](nsdecimalnumberbehaviors/exceptionduringoperation(__error_leftoperand_rightoperand_)~33e8fc.md).
