---
title: "UnitTemperature"
path: /documentation/foundation/unittemperature
url: https://developer.apple.com/documentation/foundation/unittemperature
kind: class
module: Foundation
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# UnitTemperature

*Class*

A unit of measure for temperature.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```swift
class UnitTemperature
```

## Overview

You typically use instances of [`UnitTemperature`](unittemperature.md) to represent specific quantities of temperature using the [`NSMeasurement`](nsmeasurement.md) class.

### Temperature

Temperature is a comparative measure of thermal energy. The SI unit for temperature is the kelvin (K), which is defined in terms of the triple point of water. Temperature is also commonly measured by degrees of various scales, including Celsius (°C) and Fahrenheit (°F).

The [`UnitTemperature`](unittemperature.md) class defines its [`baseUnit()`](dimension/baseunit().md) to be [`kelvin`](unittemperature/kelvin.md), and provides the following units, which are initialized using [`UnitConverterLinear`](unitconverterlinear.md) converters with the specified coefficients and constants:

| Name | Method | Symbol | Coefficient | Constant |
|---|---|---|---|---|
| Kelvin | [`kelvin`](unittemperature/kelvin.md) | K | `1` | `0` |
| Degree Celsius | [`celsius`](unittemperature/celsius.md) | °C | `1.0` | `273.15` |
| Degree Fahrenheit | [`fahrenheit`](unittemperature/fahrenheit.md) | °F | `0.55555555555556` | `255.37222222222427` |

## Topics

### Accessing the Base Unit

- [`baseUnit()`](dimension/baseunit().md) — Returns the base unit.

### Accessing Predefined Units

- [`kelvin`](unittemperature/kelvin.md) — The kelvin unit of temperature.
- [`celsius`](unittemperature/celsius.md) — The degree Celsius unit of temperature.
- [`fahrenheit`](unittemperature/fahrenheit.md) — The degree Fahrenheit unit of temperature.

### Initializers

- [`init(forLocale:usage:)`](unittemperature/init(forlocale_usage_)~59fef6.md) — Creates a `UnitTemperature` which the specified `locale` prefers for the specific `usage`.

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

- [`UnitEnergy`](unitenergy.md) — A unit of measure for energy.
- [`UnitPower`](unitpower.md) — A unit of measure for power.
- [`UnitIlluminance`](unitilluminance.md) — A unit of measure for illuminance.
