---
title: "UnitElectricResistance"
path: /documentation/foundation/unitelectricresistance
url: https://developer.apple.com/documentation/foundation/unitelectricresistance
kind: class
module: Foundation
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# UnitElectricResistance

*Class*

A unit of measure for electric resistance.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```swift
class UnitElectricResistance
```

## Overview

You typically use instances of [`UnitElectricResistance`](unitelectricresistance.md) to represent specific quantities of electric resistance using the [`NSMeasurement`](nsmeasurement.md) class.

### Electric Resistance

Electric resistance is the difficulty of passing an electric current through a conductor. The SI unit for electric resistance is the ohm (Ω), which is derived as the electric resistance that produces one ampere of current between two points in conductor with one volt of electric potential difference (1Ω = 1V/1A).

The [`UnitElectricResistance`](unitelectricresistance.md) class defines its [`baseUnit()`](dimension/baseunit().md) as [`ohms`](unitelectricresistance/ohms.md), and provides the following units, which are initialized using [`UnitConverterLinear`](unitconverterlinear.md) converters with the specified coefficients:

| Name | Method | Symbol | Coefficient |
|---|---|---|---|
| Megaohms | [`megaohms`](unitelectricresistance/megaohms.md) | MΩ | `1000000.0` |
| Kiloohms | [`kiloohms`](unitelectricresistance/kiloohms.md) | kΩ | `1000.0` |
| Ohms | [`ohms`](unitelectricresistance/ohms.md) | Ω | `1.0` |
| Milliohms | [`milliohms`](unitelectricresistance/milliohms.md) | mΩ | `0.001` |
| Microohms | [`microohms`](unitelectricresistance/microohms.md) | µΩ | `0.000001` |

## Topics

### Accessing the Base Unit

- [`baseUnit()`](dimension/baseunit().md) — Returns the base unit.

### Accessing Predefined Units

- [`megaohms`](unitelectricresistance/megaohms.md) — The megaohms unit of electric resistance.
- [`kiloohms`](unitelectricresistance/kiloohms.md) — The kiloohms unit of electric resistance.
- [`ohms`](unitelectricresistance/ohms.md) — The ohms unit of electric resistance.
- [`milliohms`](unitelectricresistance/milliohms.md) — The milliohms unit of electric resistance.
- [`microohms`](unitelectricresistance/microohms.md) — The microohms unit of electric resistance.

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
- [`UnitElectricCurrent`](unitelectriccurrent.md) — A unit of measure for electric current.
- [`UnitElectricPotentialDifference`](unitelectricpotentialdifference.md) — A unit of measure for electric potential difference.
