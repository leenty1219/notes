---
title: "UnitElectricPotentialDifference"
path: /documentation/foundation/unitelectricpotentialdifference
url: https://developer.apple.com/documentation/foundation/unitelectricpotentialdifference
kind: class
module: Foundation
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# UnitElectricPotentialDifference

*Class*

A unit of measure for electric potential difference.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```swift
class UnitElectricPotentialDifference
```

## Overview

You typically use instances of [`UnitElectricPotentialDifference`](unitelectricpotentialdifference.md) to represent specific quantities of electric potential difference using the [`NSMeasurement`](nsmeasurement.md) class.

### Electric Potential Difference

Electric potential difference is the amount of electric potential energy of a point charge at a point in space. The SI unit for electric potential difference is the volt (V), which is derived as the difference in electric potential energy between two points of a linear conductor when an electric current of one ampere dissipates one watt of power between those points (1V = 1W/1A).

The [`UnitElectricPotentialDifference`](unitelectricpotentialdifference.md) class defines its [`baseUnit()`](dimension/baseunit().md) as [`volts`](unitelectricpotentialdifference/volts.md), and provides the following units, which are initialized using [`UnitConverterLinear`](unitconverterlinear.md) converters with the specified coefficients:

| Name | Method | Symbol | Coefficient |
|---|---|---|---|
| Megavolts | [`megavolts`](unitelectricpotentialdifference/megavolts.md) | MV | `1000000.0` |
| Kilovolts | [`kilovolts`](unitelectricpotentialdifference/kilovolts.md) | kV | `1000.0` |
| Volts | [`volts`](unitelectricpotentialdifference/volts.md) | V | `1.0` |
| Millivolts | [`millivolts`](unitelectricpotentialdifference/millivolts.md) | mV | `0.001` |
| Microvolts | [`microvolts`](unitelectricpotentialdifference/microvolts.md) | µV | `0.000001` |

## Topics

### Accessing the Base Unit

- [`baseUnit()`](dimension/baseunit().md) — Returns the base unit.

### Accessing Predefined Units

- [`megavolts`](unitelectricpotentialdifference/megavolts.md) — The megavolts unit of electric potential difference.
- [`kilovolts`](unitelectricpotentialdifference/kilovolts.md) — The kilovolts unit of electric potential difference.
- [`volts`](unitelectricpotentialdifference/volts.md) — The volts unit of electric potential difference.
- [`millivolts`](unitelectricpotentialdifference/millivolts.md) — The millivolts unit of electric potential difference.
- [`microvolts`](unitelectricpotentialdifference/microvolts.md) — The microvolts unit of electric potential difference.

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
- [`UnitElectricResistance`](unitelectricresistance.md) — A unit of measure for electric resistance.
