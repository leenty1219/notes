---
title: "UnitFuelEfficiency"
path: /documentation/foundation/unitfuelefficiency
url: https://developer.apple.com/documentation/foundation/unitfuelefficiency
kind: class
module: Foundation
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# UnitFuelEfficiency

*Class*

A unit of measure for fuel efficiency.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```swift
class UnitFuelEfficiency
```

## Overview

You typically use instances of [`UnitFuelEfficiency`](unitfuelefficiency.md) to represent specific quantities of fuel efficiency using the [`NSMeasurement`](nsmeasurement.md) class.

### Fuel Efficiency

Fuel efficiency corresponds to the thermal efficiency of a process that converts the chemical potential energy of a fuel into kinetic energy. Fuel efficiency can be expressed by SI derived units in terms of cubic meters per meter (m3/m), but is more commonly expressed in terms of liters per kilometer (L/km) and miles per gallon (mpg).

The [`UnitFuelEfficiency`](unitfuelefficiency.md) class defines its [`baseUnit()`](dimension/baseunit().md) as [`litersPer100Kilometers`](unitfuelefficiency/litersper100kilometers.md), and provides the following units:

| Name | Method | Symbol |
|---|---|---|
| Liters Per 100 Kilometers | [`litersPer100Kilometers`](unitfuelefficiency/litersper100kilometers.md) | L/100km |
| Miles Per Gallon | [`milesPerGallon`](unitfuelefficiency/milespergallon.md) | mpg |
| Miles Per Imperial Gallon | [`milesPerImperialGallon`](unitfuelefficiency/milesperimperialgallon.md) | mpg |

## Topics

### Accessing the Base Unit

- [`baseUnit()`](dimension/baseunit().md) — Returns the base unit.

### Accessing Predefined Units

- [`milesPerImperialGallon`](unitfuelefficiency/milesperimperialgallon.md) — The miles per imperial gallon unit of fuel efficiency.
- [`litersPer100Kilometers`](unitfuelefficiency/litersper100kilometers.md) — The liters per 100 kilometers unit of fuel efficiency.
- [`milesPerGallon`](unitfuelefficiency/milespergallon.md) — The miles per gallon unit of fuel efficiency.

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
