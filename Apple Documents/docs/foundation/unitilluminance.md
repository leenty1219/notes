---
title: "UnitIlluminance"
path: /documentation/foundation/unitilluminance
url: https://developer.apple.com/documentation/foundation/unitilluminance
kind: class
module: Foundation
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# UnitIlluminance

*Class*

A unit of measure for illuminance.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```swift
class UnitIlluminance
```

## Overview

You typically use instances of [`UnitIlluminance`](unitilluminance.md) to represent specific quantities of illuminance using the [`NSMeasurement`](nsmeasurement.md) class.

### Illuminance

Illuminance is the luminous flux incident on a surface. The SI unit for illuminance is the lux (lx), which is derived as one lumen per square meter (1lm / 1m2).

The [`UnitIlluminance`](unitilluminance.md) class defines its [`baseUnit()`](dimension/baseunit().md) as [`lux`](unitilluminance/lux.md).

| Name | Method | Symbol |
|---|---|---|
| Lux | [`lux`](unitilluminance/lux.md) | lx |

## Topics

### Accessing the Base Unit

- [`baseUnit()`](dimension/baseunit().md) — Returns the base unit.

### Accesing Predefined Units

- [`lux`](unitilluminance/lux.md) — The lux unit of illuminance.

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
- [`UnitTemperature`](unittemperature.md) — A unit of measure for temperature.
