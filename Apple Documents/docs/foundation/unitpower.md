---
title: "UnitPower"
path: /documentation/foundation/unitpower
url: https://developer.apple.com/documentation/foundation/unitpower
kind: class
module: Foundation
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# UnitPower

*Class*

A unit of measure for power.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```swift
class UnitPower
```

## Overview

You typically use instances of [`UnitPower`](unitpower.md) to represent specific quantities of power using the [`NSMeasurement`](nsmeasurement.md) class.

### Power

Power is the amount of energy used over time. The SI unit for power is the watt (W), which is derived as one joule per second (1W = 1J / 1s).

The [`UnitPower`](unitpower.md) class defines its [`baseUnit()`](dimension/baseunit().md) as [`watts`](unitpower/watts.md), and provides the following units, which are initialized using [`UnitConverterLinear`](unitconverterlinear.md) converters with the specified coefficients:

| Name | Method | Symbol | Coefficient |
|---|---|---|---|
| Terawatts | [`terawatts`](unitpower/terawatts.md) | TW | `1e12` |
| Gigawatts | [`gigawatts`](unitpower/gigawatts.md) | GW | `1e9` |
| Megawatts | [`megawatts`](unitpower/megawatts.md) | MW | `1000000.0` |
| Kilowatts | [`kilowatts`](unitpower/kilowatts.md) | kW | `1000.0` |
| Watts | [`watts`](unitpower/watts.md) | W | `1` |
| Milliwatts | [`milliwatts`](unitpower/milliwatts.md) | mW | `0.001` |
| Microwatts | [`microwatts`](unitpower/microwatts.md) | µW | `0.000001` |
| Nanowatts | [`nanowatts`](unitpower/nanowatts.md) | nW | `1e-9` |
| Picowatts | [`picowatts`](unitpower/picowatts.md) | pW | `1e-12` |
| Femtowatts | [`femtowatts`](unitpower/femtowatts.md) | fW | `1e-15` |
| Horsepower | [`horsepower`](unitpower/horsepower.md) | hp | `745.7` |

## Topics

### Accessing the Base Unit

- [`baseUnit()`](dimension/baseunit().md) — Returns the base unit.

### Accessing Predefined Units

- [`terawatts`](unitpower/terawatts.md) — The terawatts unit of power.
- [`gigawatts`](unitpower/gigawatts.md) — The gigawatts unit of power.
- [`megawatts`](unitpower/megawatts.md) — The megawatts unit of power.
- [`kilowatts`](unitpower/kilowatts.md) — The kilowatts unit of power.
- [`watts`](unitpower/watts.md) — The watts unit of power.
- [`milliwatts`](unitpower/milliwatts.md) — The milliwatts unit of power.
- [`microwatts`](unitpower/microwatts.md) — The microwatts unit of power.
- [`nanowatts`](unitpower/nanowatts.md) — The nanowatts unit of power.
- [`picowatts`](unitpower/picowatts.md) — The picowatts unit of power.
- [`femtowatts`](unitpower/femtowatts.md) — The femtowatts unit of power.
- [`horsepower`](unitpower/horsepower.md) — The horsepower unit of power.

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
- [`UnitTemperature`](unittemperature.md) — A unit of measure for temperature.
- [`UnitIlluminance`](unitilluminance.md) — A unit of measure for illuminance.
