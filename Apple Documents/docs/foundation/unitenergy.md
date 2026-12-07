---
title: "UnitEnergy"
path: /documentation/foundation/unitenergy
url: https://developer.apple.com/documentation/foundation/unitenergy
kind: class
module: Foundation
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# UnitEnergy

*Class*

A unit of measure for energy.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```swift
class UnitEnergy
```

## Overview

You typically use instances of [`UnitEnergy`](unitenergy.md) to represent specific quantities of energy using the [`NSMeasurement`](nsmeasurement.md) class.

### Energy

Energy is a fundamental property of matter than can be transferred and converted into different forms, such as kinetic, electric, and thermal. The SI unit for energy is the joule (J), which is derived as the work of one meter of displacement in the direction of a force of one newton (1J = 1N ∙ 1m). It can also be derived as the work required to displace an electric charge of one coulomb through an electrical potential difference of one volt (1J = 1C ∙ 1V), or the work required to produce one watt of power for one second (1J = 1W ∙ 1s). Energy is also commonly expressed in terms of the calorie (cal), or the energy needed to raise the temperature of one gram of water by one degree Celsius at a pressure of one atmosphere (1cal ≡ 4.184J).

The [`UnitEnergy`](unitenergy.md) class defines its [`baseUnit()`](dimension/baseunit().md) as [`joules`](unitenergy/joules.md), and provides the following units, which are initialized using [`UnitConverterLinear`](unitconverterlinear.md) converters with the specified coefficients:

| Name | Method | Symbol | Coefficient |
|---|---|---|---|
| Kilojoules | [`kilojoules`](unitenergy/kilojoules.md) | kJ | `1000.0` |
| Joules | [`joules`](unitenergy/joules.md) | J | `1.0` |
| Kilocalories | [`kilocalories`](unitenergy/kilocalories.md) | kCal | `4184.0` |
| Calories | [`calories`](unitenergy/calories.md) | cal | `4.184` |
| Kilowatt Hours | [`kilowattHours`](unitenergy/kilowatthours.md) | kWh | `3600000.0` |

## Topics

### Accessing the Base Unit

- [`baseUnit()`](dimension/baseunit().md) — Returns the base unit.

### Accessing Predefined Units

- [`kilojoules`](unitenergy/kilojoules.md) — The kilojoules unit of energy.
- [`joules`](unitenergy/joules.md) — The joules unit of energy.
- [`kilocalories`](unitenergy/kilocalories.md) — The kilocalories unit of energy.
- [`calories`](unitenergy/calories.md) — The calories unit of energy.
- [`kilowattHours`](unitenergy/kilowatthours.md) — The kilowatt hours unit of energy.

### Classes

- [`UnitEnergy.EnergyKit`](unitenergy/energykit.md)

### Initializers

- [`init(forLocale:usage:)`](unitenergy/init(forlocale_usage_)~59fef6.md) — Creates a `UnitEnergy` which the specified `locale` prefers for the specific `usage`.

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

### Energy, Heat, and Light

- [`UnitPower`](unitpower.md) — A unit of measure for power.
- [`UnitTemperature`](unittemperature.md) — A unit of measure for temperature.
- [`UnitIlluminance`](unitilluminance.md) — A unit of measure for illuminance.
