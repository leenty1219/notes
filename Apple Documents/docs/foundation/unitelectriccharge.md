---
title: "UnitElectricCharge"
path: /documentation/foundation/unitelectriccharge
url: https://developer.apple.com/documentation/foundation/unitelectriccharge
kind: class
module: Foundation
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# UnitElectricCharge

*Class*

A unit of measure for electric charge.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```swift
class UnitElectricCharge
```

## Overview

You typically use instances of [`UnitElectricCharge`](unitelectriccharge.md) to represent specific quantities of electric charge using the [`NSMeasurement`](nsmeasurement.md) class.

### Electric Charge

Electric charge is a fundamental physical property of matter that causes it to experience a force within an electromagnetic field. The SI unit for electric charge is the coulomb (C), which is defined as the amount of charge carried by a current of one ampere in one second (1C = 1A · 1s). Charge is also commonly expressed in terms of ampere hours (Ah).

The [`UnitElectricCharge`](unitelectriccharge.md) class defines its [`baseUnit()`](dimension/baseunit().md) as [`coulombs`](unitelectriccharge/coulombs.md), and provides the following units, which are initialized using [`UnitConverterLinear`](unitconverterlinear.md) converters with the specified coefficients:

| Name | Method | Symbol | Coefficient |
|---|---|---|---|
| Coulombs | [`coulombs`](unitelectriccharge/coulombs.md) | C | `1.0` |
| Megaampere Hours | [`megaampereHours`](unitelectriccharge/megaamperehours.md) | MAh | `3.6e9` |
| Kiloampere Hours | [`kiloampereHours`](unitelectriccharge/kiloamperehours.md) | kAh | `3600000.0` |
| Ampere Hours | [`ampereHours`](unitelectriccharge/amperehours.md) | Ah | `3600.0` |
| Milliampere Hours | [`milliampereHours`](unitelectriccharge/milliamperehours.md) | mAh | `3.6` |
| Microampere Hours | [`microampereHours`](unitelectriccharge/microamperehours.md) | µAh | `0.0036` |

## Topics

### Accessing the Base Unit

- [`baseUnit()`](dimension/baseunit().md) — Returns the base unit.

### Accessing Predefined Units

- [`coulombs`](unitelectriccharge/coulombs.md) — The coulombs unit of electric charge.
- [`megaampereHours`](unitelectriccharge/megaamperehours.md) — The megaampere hours unit of electric charge.
- [`kiloampereHours`](unitelectriccharge/kiloamperehours.md) — The kiloampere hours unit of electric charge.
- [`ampereHours`](unitelectriccharge/amperehours.md) — The ampere hours unit of electric charge.
- [`milliampereHours`](unitelectriccharge/milliamperehours.md) — The milliampere hours unit of electric charge.
- [`microampereHours`](unitelectriccharge/microamperehours.md) — The microampere hours unit of electric charge.

## Relationships

### Inherits From

- [`Dimension`](dimension.md) — An abstract class representing a dimensional unit of measure.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSCopying`](nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Electricity

- [`UnitElectricCurrent`](unitelectriccurrent.md) — A unit of measure for electric current.
- [`UnitElectricPotentialDifference`](unitelectricpotentialdifference.md) — A unit of measure for electric potential difference.
- [`UnitElectricResistance`](unitelectricresistance.md) — A unit of measure for electric resistance.
