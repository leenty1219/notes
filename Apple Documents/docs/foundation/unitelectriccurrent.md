---
title: "UnitElectricCurrent"
path: /documentation/foundation/unitelectriccurrent
url: https://developer.apple.com/documentation/foundation/unitelectriccurrent
kind: class
module: Foundation
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# UnitElectricCurrent

*Class*

A unit of measure for electric current.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```swift
class UnitElectricCurrent
```

## Overview

You typically use instances of [`UnitElectricCurrent`](unitelectriccurrent.md) to represent specific quantities of electric current using the [`NSMeasurement`](nsmeasurement.md) class.

### Electric Current

Electric current is the flow of electric charge. The SI unit for electric current is the ampere (A), which is defined in terms the production of electromagnetic force between two parallel linear conductors. It can also be expressed as the flow of one coulomb per second (1A = 1C / s).

The [`UnitElectricCurrent`](unitelectriccurrent.md) class defines its [`baseUnit()`](dimension/baseunit().md) as [`amperes`](unitelectriccurrent/amperes.md), and provides the following units, which are initialized using [`UnitConverterLinear`](unitconverterlinear.md) converters with the specified coefficients:

| Name | Method | Symbol | Coefficient |
|---|---|---|---|
| Megaamperes | [`megaamperes`](unitelectriccurrent/megaamperes.md) | MA | `1000000.0` |
| Kiloamperes | [`kiloamperes`](unitelectriccurrent/kiloamperes.md) | kA | `1000.0` |
| Amperes | [`amperes`](unitelectriccurrent/amperes.md) | A | `1.0` |
| Milliamperes | [`milliamperes`](unitelectriccurrent/milliamperes.md) | mA | `0.001` |
| Microamperes | [`microamperes`](unitelectriccurrent/microamperes.md) | µA | `0.000001` |

## Topics

### Accessing the Base Unit

- [`baseUnit()`](dimension/baseunit().md) — Returns the base unit.

### Accessing Predefined Units

- [`megaamperes`](unitelectriccurrent/megaamperes.md) — The megaamperes unit of electric current.
- [`kiloamperes`](unitelectriccurrent/kiloamperes.md) — The kiloamperes unit of electric current.
- [`amperes`](unitelectriccurrent/amperes.md) — The amperes unit of electric current.
- [`milliamperes`](unitelectriccurrent/milliamperes.md) — The milliamperes unit of electric current.
- [`microamperes`](unitelectriccurrent/microamperes.md) — The microamperes unit of electric current.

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

- [`UnitElectricCharge`](unitelectriccharge.md) — A unit of measure for electric charge.
- [`UnitElectricPotentialDifference`](unitelectricpotentialdifference.md) — A unit of measure for electric potential difference.
- [`UnitElectricResistance`](unitelectricresistance.md) — A unit of measure for electric resistance.
