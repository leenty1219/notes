---
title: "NSDecimalNumber"
path: /documentation/foundation/nsdecimalnumber
url: https://developer.apple.com/documentation/foundation/nsdecimalnumber
kind: class
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSDecimalNumber

*Class*

An object for representing and performing arithmetic on base-10 numbers.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class NSDecimalNumber
```

## Overview

In Swift, this object bridges to [`Decimal`](decimal.md); use [`NSDecimalNumber`](nsdecimalnumber.md) when you need reference semantics or other Foundation-specific behavior.

`NSDecimalNumber`, an immutable subclass of `NSNumber`, provides an object-oriented wrapper for doing base-10 arithmetic. An instance can represent any number that can be expressed as `mantissa x 10^exponent` where mantissa is a decimal integer up to 38 digits long, and exponent is an integer from –128 through 127.

> **Important**
>
>  The Swift overlay to the Foundation framework provides the [`Decimal`](decimal.md) structure, which bridges to the [`NSDecimalNumber`](nsdecimalnumber.md) class. For more information about value types, see [Working with Foundation Types](../swift/working-with-foundation-types.md).

## Topics

### Creating a Decimal Number

- [`one`](nsdecimalnumber/one.md) — A decimal number equivalent to the number 1.0.
- [`zero`](nsdecimalnumber/zero.md) — A decimal number equivalent to the number 0.0.
- [`notANumber`](nsdecimalnumber/notanumber.md) — A decimal number that specifies no number.

### Initializing a Decimal Number

- [`init(decimal:)`](nsdecimalnumber/init(decimal_)~6fc15f.md) — Initializes a decimal number to represent a given decimal.
- [`init(mantissa:exponent:isNegative:)`](nsdecimalnumber/init(mantissa_exponent_isnegative_)~63a516.md) — Initializes a decimal number using the given mantissa, exponent, and sign.
- [`init(string:)`](nsdecimalnumber/init(string_)~61b880.md) — Initializes a decimal number so that its value is equivalent to that in a given numeric string.
- [`init(string:locale:)`](nsdecimalnumber/init(string_locale_)~e7e6c6.md) — Initializes a decimal number so that its value is equivalent to that in a given numeric string, interpreted using a given locale.

### Performing Arithmetic

- [`adding(_:)`](nsdecimalnumber/adding(__)~2866f2.md) — Adds this number to another given number.
- [`subtracting(_:)`](nsdecimalnumber/subtracting(__)~16d7a3.md) — Subtracts another given number from this one.
- [`multiplying(by:)`](nsdecimalnumber/multiplying(by_)~46d248.md) — Multiplies the number by another given number.
- [`dividing(by:)`](nsdecimalnumber/dividing(by_)~bca52c.md) — Divides the number by another given number.
- [`raising(toPower:)`](nsdecimalnumber/raising(topower_)~1a8ddc.md) — Raises the number to a given power.
- [`multiplying(byPowerOf10:)`](nsdecimalnumber/multiplying(bypowerof10_)~400925.md) — Multiplies the number by 10 raised to the given power.
- [`adding(_:withBehavior:)`](nsdecimalnumber/adding(__withbehavior_)~ae320b.md) — Adds this number to another given number using the specified behavior.
- [`subtracting(_:withBehavior:)`](nsdecimalnumber/subtracting(__withbehavior_)~5c5f38.md) — Subtracts this a given number from this one using the specified behavior.
- [`multiplying(by:withBehavior:)`](nsdecimalnumber/multiplying(by_withbehavior_)~fbb1e6.md) — Multiplies this number by another given number using the specified behavior.
- [`dividing(by:withBehavior:)`](nsdecimalnumber/dividing(by_withbehavior_)~c57e6a.md) — Divides this number by another given number using the specified behavior.
- [`raising(toPower:withBehavior:)`](nsdecimalnumber/raising(topower_withbehavior_)~7bcf88.md) — Raises the number to a given power using the specified behavior.
- [`multiplying(byPowerOf10:withBehavior:)`](nsdecimalnumber/multiplying(bypowerof10_withbehavior_)~1c64a9.md) — Multiplies the number by 10 raised to the given power using the specified behavior.

### Rounding Off

- [`rounding(accordingToBehavior:)`](nsdecimalnumber/rounding(accordingtobehavior_)~d3f34e.md) — Returns a rounded version of the decimal number using the specified rounding behavior.

### Managing Behavior

- [`defaultBehavior`](nsdecimalnumber/defaultbehavior.md) — The way arithmetic methods round off and handle error conditions.
- [`NSDecimalNumberBehaviors`](nsdecimalnumberbehaviors.md) — A protocol that declares three methods that control the discretionary aspects of working with decimal numbers.
- [`NSDecimalNumberHandler`](nsdecimalnumberhandler.md) — A class that adopts the decimal number behaviors protocol.

### Accessing the Value

- [`decimalValue`](nsdecimalnumber/decimalvalue.md) — The decimal number’s value, expressed as an [`Decimal`](decimal.md) structure.
- [`doubleValue`](nsdecimalnumber/doublevalue.md) — The decimal number’s closest approximate `double` value.
- [`description(withLocale:)`](nsdecimalnumber/description(withlocale_)~61f96a.md) — Returns a string representation of the decimal number appropriate for the specified locale.
- [`objCType`](nsdecimalnumber/objctype.md) — A C string containing the Objective-C type for the data contained in the decimal number object.

### Comparing Decimal Numbers

- [`compare(_:)`](nsdecimalnumber/compare(__)~fdc881.md) — Compares this decimal number and another.

### Getting Maximum and Minimum Possible Values

- [`maximum`](nsdecimalnumber/maximum.md) — Returns the largest possible value of a decimal number.
- [`minimum`](nsdecimalnumber/minimum.md) — Returns the smallest possible value of a decimal number.

### Recognizing Exceptions

- [`decimalNumberExactnessException`](nsexceptionname/decimalnumberexactnessexception.md) — The exception raised if there is an exactness error.
- [`decimalNumberOverflowException`](nsexceptionname/decimalnumberoverflowexception.md) — The exception raised on overflow.
- [`decimalNumberUnderflowException`](nsexceptionname/decimalnumberunderflowexception.md) — The exception raised on underflow.
- [`decimalNumberDivideByZeroException`](nsexceptionname/decimalnumberdividebyzeroexception.md) — The exception raised on divide by zero.

## Relationships

### Inherits From

- [`NSNumber`](nsnumber.md) — An object wrapper for primitive scalar numeric values.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`ExpressibleByBooleanLiteral`](../swift/expressiblebybooleanliteral.md) — A type that can be initialized with the Boolean literals `true` and `false`.
- [`ExpressibleByFloatLiteral`](../swift/expressiblebyfloatliteral.md) — A type that can be initialized with a floating-point literal.
- [`ExpressibleByIntegerLiteral`](../swift/expressiblebyintegerliteral.md) — A type that can be initialized with an integer literal.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSCopying`](nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
