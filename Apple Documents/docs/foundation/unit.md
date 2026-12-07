---
title: "Unit"
path: /documentation/foundation/unit
url: https://developer.apple.com/documentation/foundation/unit
kind: class
module: Foundation
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# Unit

*Class*

An abstract class representing a unit of measure.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```swift
class Unit
```

## Overview

Each instance of an [`Unit`](unit.md) subclass consists of a [`symbol`](unit/symbol.md), which can be used to create string representations of [`NSMeasurement`](nsmeasurement.md) objects with the [`MeasurementFormatter`](measurementformatter.md) class.

The [`Dimension`](dimension.md) subclass is an abstract class that represents a dimensional unit, which can be converted into different units of the same type. The Foundation framework provides several concrete [`Dimension`](dimension.md) subclasses to represent the most common physical quantities, including mass, length, duration, and speed.

### Subclassing Notes

[`Unit`](unit.md) is intended for subclassing. For dimensional units, you should use one of the Apple provided [`Dimension`](dimension.md) subclasses listed in Table 1 of [`Dimension`](dimension.md), or create a custom subclass of [`Dimension`](dimension.md). You can create a direct subclass of [`Unit`](unit.md) to represent a custom dimensionless unit, such as a count, score, or ratio.

## Topics

### Accessing Properties

- [`symbol`](unit/symbol.md) — The symbolic representation of the unit.

### Creating Units

- [`init(symbol:)`](unit/init(symbol_)~dbc225.md) — Initializes a new unit with the specified symbol.

### Initializers

- [`init(coder:)`](unit/init(coder_)~4dd5ba.md)

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Inherited By

- [`Dimension`](dimension.md) — An abstract class representing a dimensional unit of measure.
- [`UnitEnergy.EnergyKit`](unitenergy/energykit.md)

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

### Essentials

- [`Measurement`](measurement.md) — A numeric quantity labeled with a unit of measure, with support for unit conversion and unit-aware calculations.
- [`NSMeasurement`](nsmeasurement.md) — A numeric quantity labeled with a unit of measure, with support for unit conversion and unit-aware calculations.
- [`Dimension`](dimension.md) — An abstract class representing a dimensional unit of measure.
