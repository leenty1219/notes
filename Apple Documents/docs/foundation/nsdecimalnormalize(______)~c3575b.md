---
title: "NSDecimalNormalize(_:_:_:)"
path: /documentation/foundation/nsdecimalnormalize(_:_:_:)
url: https://developer.apple.com/documentation/foundation/nsdecimalnormalize(_:_:_:)
kind: func
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSDecimalNormalize(_:_:_:)

*Function*

Normalizes the internal format of two decimal numbers to simplify later operations.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func NSDecimalNormalize(_ number1: UnsafeMutablePointer<Decimal>, _ number2: UnsafeMutablePointer<Decimal>, _ roundingMode: NSDecimalNumber.RoundingMode) -> NSDecimalNumber.CalculationError
```

## Discussion

[`Decimal`](decimal.md) instances are represented in memory as a mantissa and an exponent, expressing the value mantissa x 10^exponent. A number can have many representations; for example, the following table lists several valid representations for the number 100:

| Mantissa | Exponent |
|---|---|
| 100 | 0 |
| 10 | 1 |
| 1 | 2 |

Format `number1` and `number2` so that they have equal exponents. This format makes addition and subtraction very convenient. Both [`NSDecimalAdd(_:_:_:_:)`](nsdecimaladd(________)~c5c6c5.md) and [`NSDecimalSubtract(_:_:_:_:)`](nsdecimalsubtract(________)~e7d7a4.md) call [`NSDecimalNormalize(_:_:_:)`](nsdecimalnormalize(______)~c3575b.md). You may want to use it if you write more complicated addition or subtraction routines.

For explanations of the possible return values, see [`NSDecimalAdd(_:_:_:_:)`](nsdecimaladd(________)~c5c6c5.md).

For more information, see [Number and Value Programming Topics](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/NumbersandValues/NumbersandValues.html#//apple_ref/doc/uid/10000038i).

## See Also

### Performing arithmetic using references

- [`NSDecimalCompact(_:)`](nsdecimalcompact(__)~4e87ba.md) — Compacts the decimal structure for efficiency.
- [`NSDecimalAdd(_:_:_:_:)`](nsdecimaladd(________)~c5c6c5.md) — Adds two decimal values.
- [`NSDecimalSubtract(_:_:_:_:)`](nsdecimalsubtract(________)~e7d7a4.md) — Subtracts one decimal value from another.
- [`NSDecimalDivide(_:_:_:_:)`](nsdecimaldivide(________)~70ff96.md) — Divides one decimal value by another.
- [`NSDecimalMultiply(_:_:_:_:)`](nsdecimalmultiply(________)~06c9c2.md) — Multiplies two decimal numbers together.
- [`NSDecimalMultiplyByPowerOf10(_:_:_:_:)`](nsdecimalmultiplybypowerof10(________)~9b9db3.md) — Multiplies a decimal by the specified power of 10.
- [`NSDecimalRound(_:_:_:_:)`](nsdecimalround(________)~4aa957.md) — Rounds off the decimal value.
- [`NSDecimalPower(_:_:_:_:)`](nsdecimalpower(________)~7bb196.md) — Raises the decimal value to the specified power.
- [`Decimal.RoundingMode`](decimal/roundingmode.md) — An alias for an enumeration that specifies possible rounding modes.
- [`NSDecimalNumber.RoundingMode`](nsdecimalnumber/roundingmode.md) — These constants specify rounding behaviors.
- [`Decimal.CalculationError`](decimal/calculationerror.md) — An alias for a type that specifies possible calculation errors.
- [`NSDecimalNumber.CalculationError`](nsdecimalnumber/calculationerror.md) — Calculation error constants used to describe an error in [`exceptionDuringOperation(_:error:leftOperand:rightOperand:)`](nsdecimalnumberbehaviors/exceptionduringoperation(__error_leftoperand_rightoperand_)~33e8fc.md).
