---
title: "Decimal"
path: /documentation/foundation/decimal
url: https://developer.apple.com/documentation/foundation/decimal
kind: struct
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# Decimal

*Structure*

A structure representing a base-10 number.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
struct Decimal
```

## Topics

### Creating an empty decimal

- [`init()`](decimal/init().md) — Creates a decimal initialized to `0`.

### Creating a decimal from components

- [`init(sign:exponent:significand:)`](decimal/init(sign_exponent_significand_)~8a996c.md) — Creates a decimal initialized with the given sign, exponent, and significand.

### Creating a decimal from a floating point number

- [`init(_:)`](decimal/init(__)-6wgru~2d337d.md) — Creates and initializes a decimal with the provided floating point value.
- [`init(floatLiteral:)`](decimal/init(floatliteral_)~a3d5c2.md) — Creates and initializes a decimal with the provided floating point value.

### Creating a decimal from an integer

- [`init(exactly:)`](decimal/init(exactly_)~ca1432.md) — Creates a new decimal value exactly representing the provided integer.
- [`init(_:)`](decimal/init(__)-2tcho~22b744.md) — Creates and initializes a decimal with the provided integer value.
- [`init(_:)`](decimal/init(__)-4gk29~a1ecb8.md) — Creates and initializes a decimal with the provided integer value.
- [`init(_:)`](decimal/init(__)-5aznh~74b536.md) — Creates and initializes a decimal with the provided integer value.
- [`init(_:)`](decimal/init(__)-7dmlc~fae387.md) — Creates and initializes a decimal with the provided integer value.
- [`init(_:)`](decimal/init(__)-7a033~2c624a.md) — Creates and initializes a decimal with the provided integer value.
- [`init(integerLiteral:)`](decimal/init(integerliteral_)~bb979d.md) — Creates and initializes a decimal with the provided integer value.

### Creating a decimal from an unsigned integer

- [`init(_:)`](decimal/init(__)-2lxxy~7b1596.md) — Creates and initializes a decimal with the provided unsigned integer value.
- [`init(_:)`](decimal/init(__)-4gbgq~6b8756.md) — Creates and initializes a decimal with the provided unsigned integer value.
- [`init(_:)`](decimal/init(__)-9lio1~b8de4b.md) — Creates and initializes a decimal with the provided unsigned integer value.
- [`init(_:)`](decimal/init(__)-9okou~bdfcd3.md) — Creates and initializes a decimal with the provided unsigned integer value.
- [`init(_:)`](decimal/init(__)-43cx6~cde29a.md) — Creates and initializes a decimal with the provided unsigned integer value.

### Creating a decimal from another decimal

- [`init(signOf:magnitudeOf:)`](decimal/init(signof_magnitudeof_)~1a0147.md) — Creates and initializes a decimal with the sign and magnitude of the given decimals.
- [`NSDecimalCopy(_:_:)`](nsdecimalcopy(____)~d64afd.md) — Copies the value of a decimal number.

### Creating a decimal by parsing a string

- [`init(_:format:lenient:)`](decimal/init(__format_lenient_)-6fk71~e1eb2b.md) — Creates and initializes a decimal by parsing a string according to the provided format style.
- [`init(_:format:lenient:)`](decimal/init(__format_lenient_)-8t5o2~70c071.md) — Creates and initializes a decimal by parsing a string according to the provided currency format style.
- [`init(_:format:lenient:)`](decimal/init(__format_lenient_)-3u6o6~6251d9.md) — Creates and initializes a percentage decimal by parsing a string according to the provided format style.
- [`init(string:locale:)`](decimal/init(string_locale_)~e7e6c6.md) — Creates and initializes a decimal by parsing a string according to the provided locale’s conventions.
- [`init(_:strategy:)`](decimal/init(__strategy_)~7ee167.md) — Creates and initializes a decimal by parsing an arbitrary type according to the provided parse strategy.
- [`Decimal.ParseStrategy`](decimal/parsestrategy.md) — A parse strategy for creating decimal values from formatted strings.

### Performing arithmetic

- [`pow(_:_:)`](pow(____)~c43614.md) — Returns a decimal number raised to a given power.

### Performing arithmetic using references

- [`NSDecimalCompact(_:)`](nsdecimalcompact(__)~4e87ba.md) — Compacts the decimal structure for efficiency.
- [`NSDecimalAdd(_:_:_:_:)`](nsdecimaladd(________)~c5c6c5.md) — Adds two decimal values.
- [`NSDecimalSubtract(_:_:_:_:)`](nsdecimalsubtract(________)~e7d7a4.md) — Subtracts one decimal value from another.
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

### Getting a decimal’s characteristics

- [`sign`](decimal/sign.md) — The sign of the decimal.
- [`exponent`](decimal/exponent.md) — The exponent of the decimal.
- [`significand`](decimal/significand.md) — The significand of the decimal.
- [`magnitude`](decimal/magnitude.md) — The magnitude of this decimal.
- [`floatingPointClass`](decimal/floatingpointclass.md) — The IEEE 754 class of this type.
- [`isCanonical`](decimal/iscanonical.md) — A Boolean value indicating whether the representation of this decimal is canonical.
- [`isFinite`](decimal/isfinite.md) — A Boolean value indicating whether this decimal is zero, subnormal, or normal (not infinity or NaN).
- [`isInfinite`](decimal/isinfinite.md) — A Boolean value indicating whether this decimal is infinity.
- [`isNaN`](decimal/isnan.md) — A Boolean value indicating whether this decimal is NaN.
- [`isNormal`](decimal/isnormal.md) — A Boolean value indicating whether this decimal is normal (not zero, subnormal, infinity, or NaN).
- [`isSignMinus`](decimal/issignminus.md) — A Boolean value indicating whether this decimal has a negative sign.
- [`isSignaling`](decimal/issignaling.md) — A Boolean value indicating whether this decimal is a signaling NaN.``
- [`isSignalingNaN`](decimal/issignalingnan.md) — A Boolean value indicating whether this decimal is a signaling NaN.
- [`isSubnormal`](decimal/issubnormal.md) — A Boolean value indicating whether this decimal is subnormal.
- [`isZero`](decimal/iszero.md) — A Boolean value indicating whether this value is zero.
- [`nextDown`](decimal/nextdown.md) — The greatest representable value that is less than this decimal.
- [`nextUp`](decimal/nextup.md) — The least representable value that is greater than this decimal.
- [`ulp`](decimal/ulp.md) — The unit in the last place of the decimal.

### Getting particular decimals

- [`greatestFiniteMagnitude`](decimal/greatestfinitemagnitude.md) — The decimal that contains the largest possible non-infinite magnitude for the underlying representation.
- [`leastFiniteMagnitude`](decimal/leastfinitemagnitude.md) — The decimal that contains the smallest possible non-infinite magnitude for the underlying representation.
- [`leastNonzeroMagnitude`](decimal/leastnonzeromagnitude.md) — The decimal value that represents the smallest possible non-zero value for the underlying representation.
- [`leastNormalMagnitude`](decimal/leastnormalmagnitude.md) — The decimal value that represents the smallest possible normal magnitude for the underlying representation.
- [`pi`](decimal/pi.md) — The mathematical constant pi.
- [`nan`](decimal/nan.md) — The value that represents “not a number.”
- [`quietNaN`](decimal/quietnan.md) — A quiet representation of not-a-number.
- [`radix`](decimal/radix.md) — The radix used by decimal numbers.
- [`NSDecimalMaxSize`](nsdecimalmaxsize.md) — The maximum size of [`Decimal`](decimal.md).
- [`NSDecimalNoScale`](nsdecimalnoscale.md) — Specifies that the number of digits allowed after the decimal separator in a decimal number should not be limited.

### Formatting decimals

- [`formatted()`](decimal/formatted().md) — Formats the decimal using a default localized format style.
- [`formatted(_:)`](decimal/formatted(__)~a4aaa2.md) — Formats the decimal using the provided format style.
- [`Decimal.FormatStyle`](decimal/formatstyle.md) — A structure that converts between decimal values and their textual representations.

### Converting between decimals and strings

- [`NSDecimalString(_:_:)`](nsdecimalstring(____)~a819c5.md) — Returns a string representation of the decimal value appropriate for the specified locale.

### Comparing decimals

- [`isEqual(to:)`](decimal/isequal(to_)~36f94a.md) — Indicates whether this decimal is equal to the specified one.
- [`isLess(than:)`](decimal/isless(than_)~6bf992.md) — Indicates whether this decimal is less than the specified one.
- [`isLessThanOrEqualTo(_:)`](decimal/islessthanorequalto(__)~389129.md) — Indicates whether this decimal is less than or equal to the specified one.
- [`isTotallyOrdered(belowOrEqualTo:)`](decimal/istotallyordered(beloworequalto_)~917337.md) — Returns a Boolean value indicating whether this instance should precede the given value in an ascending sort.
- [`distance(to:)`](decimal/distance(to_)~55ea9d.md) — Returns the distance from this value to the specified value.
- [`advanced(by:)`](decimal/advanced(by_)~eca6cf.md) — Returns a new value advanced by the given distance.
- [`NSDecimalCompare(_:_:)`](nsdecimalcompare(____)~be1f9d.md) — Compares two decimal values.

### Using reference types

- [`NSDecimalNumber`](nsdecimalnumber.md) — An object for representing and performing arithmetic on base-10 numbers.

### Supporting Types

- [`Decimal.FormatStyle`](decimal/formatstyle.md) — A structure that converts between decimal values and their textual representations.

### Operators

- [`/(_:_:)`](decimal/_(____)~bdf795.md) — Divides one decimal number by another.
- [`/=(_:_:)`](decimal/_=(____)~dff60d.md) — Divides one decimal number by another, storing the result in the first number.

### Default Implementations

- [AdditiveArithmetic Implementations](decimal/additivearithmetic-implementations.md)
- [ExpressibleByFloatLiteral Implementations](decimal/expressiblebyfloatliteral-implementations.md)
- [ExpressibleByIntegerLiteral Implementations](decimal/expressiblebyintegerliteral-implementations.md)
- [Numeric Implementations](decimal/numeric-implementations.md)
- [SignedNumeric Implementations](decimal/signednumeric-implementations.md)
- [Strideable Implementations](decimal/strideable-implementations.md)

## Relationships

### Conforms To

- [`AdditiveArithmetic`](../swift/additivearithmetic.md) — A type with values that support addition and subtraction.
- [`Comparable`](../swift/comparable.md) — A type that can be compared using the relational operators `<`, `<=`, `>=`, and `>`.
- [`ConvertibleFromGeneratedContent`](../foundationmodels/convertiblefromgeneratedcontent.md) — A type that can be initialized from generated content.
- [`ConvertibleToGeneratedContent`](../foundationmodels/convertibletogeneratedcontent.md) — A type that can be converted to generated content.
- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Decodable`](../swift/decodable.md) — A type that can decode itself from an external representation.
- [`Encodable`](../swift/encodable.md) — A type that can encode itself to an external representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`ExpressibleByFloatLiteral`](../swift/expressiblebyfloatliteral.md) — A type that can be initialized with a floating-point literal.
- [`ExpressibleByIntegerLiteral`](../swift/expressiblebyintegerliteral.md) — A type that can be initialized with an integer literal.
- [`Generable`](../foundationmodels/generable.md) — A type that the model uses when responding to prompts.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`InstructionsRepresentable`](../foundationmodels/instructionsrepresentable.md) — A type that can be represented as instructions.
- [`Numeric`](../swift/numeric.md) — A type with values that support multiplication.
- [`Plottable`](../charts/plottable.md) — A type that can serve as data to plot in a chart.
- [`PromptRepresentable`](../foundationmodels/promptrepresentable.md) — A type whose value can represent a prompt.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`SignedNumeric`](../swift/signednumeric.md) — A numeric type with a negation operation.
- [`Strideable`](../swift/strideable.md) — A type representing continuous, one-dimensional values that can be offset and measured.

## See Also

### Numbers

- [`Int`](../swift/int.md) — A signed integer value type.
- [`Double`](../swift/double.md) — A double-precision (64-bit), floating-point value type.
- [`NumberFormatter`](numberformatter.md) — A formatter that converts between numeric values and their textual representations.
