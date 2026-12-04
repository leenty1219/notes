---
title: "Measurement"
path: /documentation/foundation/measurement
url: https://developer.apple.com/documentation/foundation/measurement
kind: struct
module: Foundation
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 10.0+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# Measurement

*Structure*

A numeric quantity labeled with a unit of measure, with support for unit conversion and unit-aware calculations.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 10.0+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```swift
struct Measurement<UnitType> where UnitType : Unit
```

## Overview

A [`Measurement`](measurement.md) object represents a quantity and unit of measure. The [`Measurement`](measurement.md) type provides a programmatic interface to converting measurements into different units, as well as calculating the sum or difference between two measurements.

[`Measurement`](measurement.md) objects are initialized with a [`Unit`](unit.md) object and double value. [`Measurement`](measurement.md) objects are immutable, and cannot be changed after being created.

Measurements support a large set of operators, including `+`, `-`, `*`, `/`, and a full set of comparison operators.

## Topics

### Creating a Measurement

- [`init(value:unit:)`](measurement/init(value_unit_)~c2486e.md) — Create a `Measurement` given a specified value and unit.

### Accessing the Value and Units

- [`unit`](measurement/unit.md) — The unit component of the measurement.
- [`value`](measurement/value.md) — The value component of the measurement.

### Converting to Other Units

- [`convert(to:)`](measurement/convert(to_)~f7794e.md) — Converts the measurement to the specified unit.
- [`converted(to:)`](measurement/converted(to_)~72fb39.md) — Returns a new measurement created by converting to the specified unit.

### Operating on a Measurement

- [`*(_:_:)`](measurement/_(____)-1d26c~5812eb.md) — Multiply a scalar value by a measurement.
- [`*(_:_:)`](measurement/_(____)-5tv8a~9a1f83.md) — Multiply a measurement by a scalar value.
- [`+(_:_:)`](measurement/+(____)-9lejn~3a0cca.md) — Add two measurements.
- [`+(_:_:)`](measurement/+(____)-4fsbl~666f74.md) — Adds two measurements of the same dimension.
- [`-(_:_:)`](measurement/-(____)-2nnoy~780e73.md) — Subtract two measurements of the same Unit.
- [`-(_:_:)`](measurement/-(____)-1a47h~b4ec75.md) — Subtract two measurements of the same Dimension.
- [`/(_:_:)`](measurement/_(____)-98s40~1c9365.md) — Divide a scalar value by a measurement.
- [`/(_:_:)`](measurement/_(____)-71kwk~fb3eee.md) — Divide a measurement by a scalar value.

### Formatting a Measurement

- [`formatted()`](measurement/formatted().md) — Generates a locale-aware string representation of a measurement using the default measurement format style.
- [`formatted(_:)`](measurement/formatted(__)~a4aaa2.md) — Generates a locale-aware string representation of a measurement using the provided measurement format style.
- [`Measurement.FormatStyle`](measurement/formatstyle.md) — A type that provides localized representations of measurements.
- [`Measurement.AttributedStyle`](measurement/attributedstyle.md) — A type that provides localized representations of measurements with an attributed string.

### Comparing Measurements

- [`<(_:_:)`](measurement/_(____)-7pou4~a98f40.md) — Compare two measurements of the same `Unit`.

### Using Reference Types

- [`NSMeasurement`](nsmeasurement.md) — A numeric quantity labeled with a unit of measure, with support for unit conversion and unit-aware calculations.

### Type Aliases

- [`Measurement.Specification`](measurement/specification.md)
- [`Measurement.UnwrappedType`](measurement/unwrappedtype.md)
- [`Measurement.ValueType`](measurement/valuetype.md)

### Type Properties

- [`defaultResolverSpecification`](measurement/defaultresolverspecification.md)

### Default Implementations

- [Comparable Implementations](measurement/comparable-implementations.md)
- [Equatable Implementations](measurement/equatable-implementations.md)

## Relationships

### Conforms To

- [`Comparable`](../swift/comparable.md) — A type that can be compared using the relational operators `<`, `<=`, `>=`, and `>`.
- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomReflectable`](../swift/customreflectable.md) — A type that explicitly supplies its own mirror.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Decodable`](../swift/decodable.md) — A type that can decode itself from an external representation.
- [`ElectricityInsightMeasure`](../energykit/electricityinsightmeasure.md) — A protocol for types that can measure electricity usage data.
- [`Encodable`](../swift/encodable.md) — A type that can encode itself to an external representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`IntentValueConvertible`](../appintents/intentvalueconvertible.md) — A protocol that allows the system to use types to as app intent parameters or properties.
- [`IntentValueExpressing`](../appintents/intentvalueexpressing.md) — A protocol for types that can create intent value expressions.
- [`ReferenceConvertible`](referenceconvertible.md) — A decoration applied to types that are backed by a Foundation reference type.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Essentials

- [`NSMeasurement`](nsmeasurement.md) — A numeric quantity labeled with a unit of measure, with support for unit conversion and unit-aware calculations.
- [`Unit`](unit.md) — An abstract class representing a unit of measure.
- [`Dimension`](dimension.md) — An abstract class representing a dimensional unit of measure.
